use crate::*;

#[typekin::integral(
    konst = nightly,
    without = external,
    with = [
        primitive_left,
        nightly,
        core_wrapping,
        core_saturating,
        core_overflowing,
    ],
)]
pub(crate) struct My32(u32);

pub(crate) const PRIMITIVE_BELOW_MY32: bool = 4u32 < My32::make(5);

#[typekin::integral(konst = nightly, without = external)]
pub(crate) struct MyAuto64(u64);

#[typekin::integral(konst = stable_1_97)]
pub(crate) struct RuntimeShifts(u32);

#[typekin::integral(domain = 1..=1000)]
pub(crate) struct ConstShifts(u16);

#[typekin::integral(konst = none)]
pub(crate) struct PointerUnsigned(usize);

#[typekin::integral(konst = none)]
pub(crate) struct PointerSigned(isize);

#[typekin::integral(konst = none)]
pub(crate) struct SignedNarrow(i16);

#[typekin::integral(
    konst = none,
    friend = _(u64) -> Make,
)]
pub(crate) struct ExplicitPointerFriend(usize);

#[cfg(target_pointer_width = "64")]
#[typekin::integral(
    konst = none,
    domain = isize::MIN..-2_147_483_648 | -isize::MAX..,
)]
pub(crate) struct PointerDomainIncludesMinimum(isize);

#[cfg(target_pointer_width = "64")]
#[typekin::integral(
    konst = none,
    domain = -isize::MAX.. | -2_147_483_648..=-2_147_483_648,
)]
pub(crate) struct PointerDomainExcludesMinimum(isize);

#[typekin::integral(konst = nightly, without = external)]
pub(crate) struct NightlyOperators(u8);

pub(crate) const CONST_ADD: NightlyOperators =
    NightlyOperators::make(20) + NightlyOperators::make(3);

pub(crate) const CONST_ADD_ASSIGN: NightlyOperators = {
    let mut lhs = NightlyOperators::make(20);
    let rhs = NightlyOperators::make(3);
    lhs += rhs;
    lhs
};

pub(crate) const CONST_OR_ASSIGN: NightlyOperators = {
    let mut lhs = NightlyOperators::make(0b1000);
    let rhs = NightlyOperators::make(0b0011);
    lhs |= rhs;
    lhs
};

#[typekin::integral(konst = nightly, without = external)]
pub(crate) struct ConstMap(u8);

pub(crate) const CONST_MAPPED: ConstMap =
    ConstMap::make(20).map(const |value| value + 3);

pub(crate) const fn accepts_final_mapping(value: u8) -> bool {
    return value == 0 || value >= 3;
}

#[typekin::integral(domain = self::accepts_final_mapping(_))]
pub(crate) struct Mapped(u8);

#[typekin::integral(konst = none)]
pub(crate) struct PlainMapped(u8);

#[typekin::integral]
pub(crate) struct FullyGenerated(u8);

#[typekin::integral(konst = none, overlay = step, with = nightly)]
pub(crate) struct RangeValue(u8);

#[typekin::integral(
    konst = none,
    overlay = [sequential, step],
    with = nightly,
)]
pub(crate) struct SequentialRangeValue(u8);

/// The `step` overlay on a domain that is one interval: `Step` stops at
/// its ends.
#[typekin::integral(overlay = step, domain = 1..=100, with = nightly)]
pub(crate) struct NightlyBounded(u8);

/// `with = nightly` without the `step` overlay: no `Step`.
#[typekin::integral(konst = none, with = nightly)]
pub(crate) struct NightlyWithoutStep(u8);

/// A saturating type's `Step::forward` stops at the domain's ends.
#[typekin::integral(
    overlay = [saturating, step],
    domain = 10..=20,
    with = nightly,
)]
pub(crate) struct NightlySaturating(u8);

#[typekin::integral(konst = nightly, without = external)]
pub(crate) struct FullyGeneratedConst(u8);

pub(crate) const FULLY_GENERATED_CLONE: FullyGeneratedConst =
    FullyGeneratedConst::make(23);

#[typekin::integral(without = debug)]
#[derive(Debug)]
pub(crate) struct ManuallyDerivedIntegral(u8);

#[typekin::integral(
    konst = nightly,
    without = external,
    with = [
        display,
        core_wrapping,
        core_saturating,
        core_overflowing,
        core_strict,
    ],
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
    with = serde,
)]
pub(crate) struct SerdeIntegral(u8);

pub(crate) const fn accepts_ranged(_: u8) -> bool {
    return true;
}

#[typekin::integral(
    konst = nightly,
    without = external,
    friend = self(u8) -> [Math, Rel],
    domain = 2..=100 & self::is_even(_) & self::is_not_fifty(_),
    with = [core_saturating, core_overflowing],
)]
pub(crate) struct Even(u8);

#[typekin::integral(
    konst = nightly,
    without = external,
    friend = [self(u8) -> [Math, Rel]],
    domain = (2..=4 | 8..10) & self::accepts_ranged(_),
)]
pub(crate) struct Ranged(u8);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroUsize(usize);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroIsize(isize);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroU8(u8);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroU16(u16);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroU32(u32);

/// `NonZeroU32` without `unsafe`: no `AsRef<u32>`.
#[typekin::integral(konst = none, domain = 1.., unsafe_code = deny)]
pub(crate) struct DeniedNonZeroU32(u32);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroU64(u64);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroU128(u128);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroI8(i8);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroI16(i16);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroI32(i32);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroI64(i64);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct NonZeroI128(i128);

#[typekin::integral(konst = none, domain = 1..)]
pub(crate) struct ExplicitlyPrivateNonZero(pub(self) u8);

#[typekin::integral(
    konst = none,
    domain = 1..,
    with = [display, serde],
)]
pub(crate) struct NonZeroSerde(u8);

#[typekin::integral(
    konst = none,
    domain = 1..=10,
    without = non_zero,
    storage = default,
)]
pub(crate) struct PrimitivePositive(u8);

#[typekin::integral(konst = nightly, domain = ..5, without = external)]
pub(crate) struct BelowFive(u8);

#[typekin::integral(konst = nightly, domain = ..=5, without = external)]
pub(crate) struct AtMostFive(u8);

#[typekin::integral(konst = nightly, domain = -2.., without = external)]
pub(crate) struct FromNegativeTwo(i8);

pub(crate) const fn is_even_i8(value: i8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(
    konst = nightly,
    without = external,
    domain = (..=-6 | 4..) & self::is_even_i8(_),
)]
pub(crate) struct SplitEven(i8);

#[typekin::integral(
    konst = nightly,
    without = [external, core_bits],
)]
pub(crate) struct CoreDisabled(u8);

/// `circular` leaves the primitive no friendship.
#[typekin::integral(konst = nightly, overlay = circular, without = external)]
pub(crate) struct SelfOperations(u8);

pub(crate) const RANGED_NUMBER: Ranged = match Ranged::try_make(3) {
    Ok(number) => number,
    Err(_) => panic!("valid ranged number rejected"),
};

#[typekin::integral(
    konst = nightly,
    without = external,
    friend = self(u16) -> [Math, Rel],
)]
pub(crate) struct CustomRaw(u16);

#[typekin::integral(konst = nightly, without = external)]
pub(crate) struct Wide(u128);

/// Deliberately not `const`: `konst = none` must leave every validating path
/// non-const, so this validator compiles.
pub(crate) fn is_odd_runtime(raw: u8) -> bool {
    return raw % 2 == 1;
}

#[typekin::integral(konst = none, domain = self::is_odd_runtime(_))]
pub(crate) struct OddAtRuntime(u8);

pub(crate) fn even_step(value: i32) -> bool {
    return value % 2 == 0;
}

#[typekin::sequential(
    konst = none,
    domain = -50..=50 & self::even_step(_),
    with = core_bits,
)]
pub(crate) struct EvenStep(i32);

// ==============================================================================

pub(crate) struct DefaultSource(pub(crate) Box<u8>);
pub(crate) struct CheckedSource(pub(crate) Box<u8>);
pub(crate) struct MathOnlySource(pub(crate) Box<u8>);
pub(crate) struct BitOnlySource(pub(crate) Box<u8>);

pub(crate) fn default_raw(source: DefaultSource) -> u8 {
    *source.0
}

pub(crate) fn checked_raw(source: CheckedSource) -> u8 {
    *source.0
}

pub(crate) fn math_only_raw(source: MathOnlySource) -> u8 {
    *source.0
}

pub(crate) fn bit_only_raw(source: BitOnlySource) -> u8 {
    *source.0
}

#[typekin::integral(
    friend = [
        default_raw(DefaultSource) -> Make,
        checked_raw(CheckedSource) -> [Make],
        math_only_raw(MathOnlySource),
        bit_only_raw(BitOnlySource) -> Bit,
        self(u8) -> Rel,
    ],
    domain = 2..=10 & self::is_even(_),
)]
pub(crate) struct Number(u8);

// ==============================================================================

#[typekin::integral(with = display)]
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
    konst = none,
    produce = OutputSource::into_output(_) -> OperatorOutput,
    with = core_wrapping,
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
    konst = nightly,
    without = external,
    produce = ConstOutputSource::into_output(_) -> OperatorOutput,
)]
pub(crate) struct ConstOutputSource(u8);

impl ConstOutputSource {
    const fn into_output(raw: u8) -> OperatorOutput {
        return OperatorOutput(raw);
    }
}

pub(crate) const CONST_OPERATOR_OUTPUT: OperatorOutput =
    ConstOutputSource::make(2) + ConstOutputSource::make(3);

#[typekin::integral(konst = nightly, produce = u8, without = external)]
pub(crate) struct ConstRawOutput(u8);

pub(crate) const CONST_RAW_OUTPUT: u8 =
    ConstRawOutput::make(2) + ConstRawOutput::make(3);

pub(crate) const fn is_at_most_ten(value: u8) -> bool {
    return value <= 10;
}

#[typekin::integral(
    konst = none,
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
    konst = none,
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

#[typekin::integral(konst = none, domain = 1.., produce = u8)]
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
    konst = none,
    produce = TargetCheckedSource::into_output(_) -> BoundedOutput,
)]
pub(crate) struct TargetCheckedSource(u8);

impl TargetCheckedSource {
    fn into_output(raw: u8) -> BoundedOutput {
        return BoundedOutput::make(raw);
    }
}

#[typekin::integral(
    konst = none,
    produce = Self(_) -> Self,
)]
pub(crate) struct ExplicitSelfOutput(u8);

#[typekin::circular(konst = none)]
pub(crate) struct CircularSequence(u8);

#[typekin::circular(konst = none)]
pub(crate) struct CircularSigned(i8);

#[typekin::delta(konst = none)]
pub(crate) struct DeltaSequence(u8);

#[typekin::wrapping(konst = none)]
pub(crate) struct WrappingSequence(u8);

#[typekin::integral(
    konst = none,
    overlay = [wrapping {}, step],
    with = nightly,
)]
pub(crate) struct WrappingRangeValue(u8);

#[typekin::integral(
    konst = none,
    overlay = wrapping {},
    domain = 1..,
)]
pub(crate) struct WrappingNonZero(u16);

/// `wrapping` stores the value as any overlay does: here in an enum over
/// `0..=9`.
#[typekin::wrapping(konst = none, domain = ..=9)]
pub(crate) struct WrappingDigit(u8);

/// `storage = niche` under `wrapping`.
#[typekin::wrapping(konst = none, domain = ..=100, storage = niche)]
pub(crate) struct WrappingNiche(u32);

/// `wrapping` keeps a visible value field: the storage is the primitive.
#[typekin::wrapping(konst = none)]
pub(crate) struct VisibleWrapping(pub u8);

#[typekin::integral(
    konst = nightly,
    without = external,
    overlay = wrapping {},
)]
pub(crate) struct ConstWrappingSequence(u8);

pub(crate) const CONST_WRAPPING_RESULT: ConstWrappingSequence =
    ConstWrappingSequence::make(u8::MAX) + ConstWrappingSequence::make(1);

#[typekin::sequential(konst = none)]
pub(crate) struct SequentialCounter(u8);

#[typekin::integral(konst = none, overlay = [sequential, delta])]
pub(crate) struct LayeredOverlays(u8);

#[typekin::point(
    konst = none,
    produce = i16,
)]
pub(crate) struct LinearPoint(i16);

#[typekin::integral(
    konst = none,
    overlay = [sequential, point],
    produce = u8,
)]
pub(crate) struct CheckedPoint(u8);

#[typekin::integral(
    konst = none,
    overlay = [wrapping, point],
    produce = u8,
)]
pub(crate) struct WrappingPoint(u8);

/// A point with a narrow domain: its differences lie outside it.
#[typekin::point(
    konst = none,
    domain = 0..144,
    produce = Self::into_offset(_) -> RowOffset,
)]
pub(crate) struct Row(i32);

impl Row {
    fn into_offset(difference: i32) -> RowOffset {
        return RowOffset::make(difference);
    }
}

#[typekin::delta(konst = none)]
pub(crate) struct RowOffset(i32);

#[typekin::nominal]
pub(crate) struct NominalCode(u16);

pub(crate) const NOMINAL_CODE: NominalCode = NominalCode::make(443);

#[typekin::nominal(konst = none)]
pub(crate) struct NominalSigned(i16);

#[typekin::nominal(konst = none, with = display)]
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
#[typekin::limit(domain = 1..=65535, with = primitive_left)]
pub(crate) struct PayloadLimit(usize);

#[typekin::limit(konst = none)]
pub(crate) struct SignedLimit(i32);

/// `with` restores the fallible conversions.
#[typekin::limit(with = try_into)]
pub(crate) struct ConvertibleLimit(u32);

/// `sequential` drops primitive comparison; a declared `Rel` friend
/// restores it, and `primitive_left` puts the primitive on the left.
#[typekin::sequential(friend = _(u16) -> Rel, with = primitive_left)]
pub(crate) struct DeclaredRelSequence(u16);

/// Constants of a non-generic typekin type match as patterns: its `==` is a
/// derived `PartialEq`. `NonZero` storage. `u8 == HubStatus` too.
#[typekin::integral(domain = 1..=9, with = primitive_left)]
pub(crate) struct HubStatus(u8);

pub(crate) const HUB_STATUS_OK: HubStatus = hub_status!(1);
pub(crate) const HUB_STATUS_TIMEOUT: HubStatus = hub_status!(4);

/// `konst = nightly`: the derive is `derive_const`.
pub(crate) const MY32_SEVEN: My32 = My32::make(7);

/// A declared `_(Self) -> Rel` says what the derive does.
#[typekin::integral(friend = _(Self) -> Rel)]
pub(crate) struct SelfRelated(u8);

pub(crate) const SELF_RELATED_ONE: SelfRelated = SelfRelated::make(1);

#[typekin::integral(konst = none, domain = self::is_even(_))]
pub(crate) struct ValidatedWithoutMake(u8);

/// Validated, with its own primitive declared a `Math` friend.
#[typekin::integral(domain = 1..=100, friend = _(u8) -> Math)]
pub(crate) struct ValidatedMathFriend(u8);

pub(crate) struct MakeSource(pub(crate) u8);

pub(crate) fn make_source_raw(source: MakeSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    konst = none,
    friend = make_source_raw(MakeSource) -> Make,
)]
pub(crate) struct MakeFriendNumber(u8);

pub(crate) struct BitSource(pub(crate) u8);

pub(crate) fn bit_source_raw(source: BitSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    konst = none,
    friend = bit_source_raw(BitSource) -> Bit,
)]
pub(crate) struct BitFriendNumber(u8);

#[typekin::integral(konst = none, without = self_math)]
pub(crate) struct WithoutSelfMath(u8);

#[typekin::integral(konst = none, without = self_bit)]
pub(crate) struct WithoutSelfBit(u8);

#[typekin::integral(konst = none, without = [partial_ord, ord])]
pub(crate) struct WithoutOrdering(u8);

/// `ord` needs `partial_ord`, so it drops beside `without = partial_ord`.
#[typekin::integral(konst = none, without = partial_ord)]
pub(crate) struct WithoutPartialOrd(u8);

#[typekin::integral(without = partial_eq)]
pub(crate) struct WithoutPartialEq(u8);

/// `ord` needs `eq`, so it drops beside `without = eq`.
#[typekin::integral(konst = none, without = eq)]
pub(crate) struct WithoutEq(u8);

pub(crate) struct XorOutput;

#[typekin::integral(
    konst = none,
    produce = Self::into_output(_) -> XorOutput,
)]
pub(crate) struct OutputWithoutXorAssign(u8);

impl OutputWithoutXorAssign {
    fn into_output(_raw: u8) -> XorOutput {
        return XorOutput;
    }
}

#[typekin::integral(konst = none)]
pub(crate) struct XorAssigned(u8);

#[typekin::integral(konst = none, without = assign)]
pub(crate) struct WithoutAssign(u8);

#[typekin::integral(konst = none, overlay = point {})]
pub(crate) struct PointOnly(u8);

#[typekin::integral(konst = none, without = from_str)]
pub(crate) struct WithoutFromStr(u8);

#[typekin::integral(konst = none)]
pub(crate) struct DefaultCoreMethods(u8);

#[typekin::integral(
    konst = stable_1_97,
    domain = isize::MIN..0 | 1..=isize::MAX,
)]
pub(crate) struct PointerNonZeroSigned(isize);

/// Typekin's `unsafe` is reported at the type's name (ADR 0011): under
/// `forbid(unsafe_code)` a type takes `unsafe_code = deny`.
#[forbid(unsafe_code)]
pub(crate) mod forbid_unsafe {
    #[typekin::integral(domain = 1.., unsafe_code = deny)]
    pub struct Positive(u32);
}

// ==============================================================================

#[typekin::delta(konst = none, with = core_bits)]
pub(crate) struct DeltaExtended(u8);

#[typekin::integral(konst = none, overlay = delta { with = core_bits })]
pub(crate) struct DeltaBodyExtended(u8);

#[typekin::integral(konst = none, overlay = int)]
pub(crate) struct IntOverlay(u8);

#[typekin::integral(konst = none, overlay = [])]
pub(crate) struct EmptyOverlayList(u8);

#[typekin::integral(
    konst = none,
    overlay = circular,
    with = core_bits,
)]
pub(crate) struct BareCircularWithCoreBits(u8);

#[typekin::integral(
    konst = none,
    overlay = [circular, point { with = core_bits }],
)]
pub(crate) struct BareMixedOverlays(u8);

#[typekin::integral(konst = none, overlay = [circular {}, point {}])]
pub(crate) struct CircularPoint(u8);

#[typekin::integral(overlay = [point, circular])]
pub(crate) struct PointCircular(i8);

#[typekin::integral(overlay = [counter, sequential])]
pub(crate) struct SequentialWithCounter(u8);

#[typekin::integral(overlay = [nominal, int])]
pub(crate) struct NumericId(u16);

#[typekin::integral(overlay = [counter, circular { with = ord }, wrapping])]
pub(crate) struct WrappingWithCounter(u8);

#[typekin::integral(konst = none, overlay = [delta, point])]
pub(crate) struct DeltaPoint(u8);

#[typekin::integral(
    konst = none,
    overlay = [int { with = core_bits }, point {}],
)]
pub(crate) struct PointResetsCoreBits(u8);

#[typekin::integral(
    konst = none,
    with = [core_bits],
    overlay = circular {
        without = [core_bits],
    },
)]
pub(crate) struct RootCoreBitsBeforeOverlay(u8);

#[typekin::integral(
    konst = none,
    overlay = circular {
        without = [core_bits],
    },
    with = [core_bits],
)]
pub(crate) struct OverlayBeforeRootCoreBits(u8);

#[typekin::integral(
    konst = none,
    overlay = [
        sequential {
            with = bit_access,
        },
        delta {
            with = core_bits,
        },
    ],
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
    konst = none,
    overlay = sequential,
    friend = [root_rhs_raw(RootRhs) -> Math],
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
    konst = none,
    friend = [root_bits_raw(RootBits) -> Bit],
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
    konst = none,
    produce = crate::fx_integral::GenericProduce::into_offset(_)
        -> GenericOffset<u32>,
)]
pub struct GenericProduce(u8);

impl GenericProduce {
    fn into_offset(raw: u8) -> GenericOffset<u32> {
        return GenericOffset(raw.into());
    }
}

#[typekin::integral(konst = none, without = serde)]
pub(crate) struct WithoutSerde(u8);

#[typekin::integral(konst = none, without = display)]
pub(crate) struct WithoutDisplay(i32);

#[typekin::integral(konst = none, friend = [])]
pub(crate) struct EmptyFriendList(u8);

#[typekin::integral(
    konst = none,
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

#[typekin::integral(domain = 1..=100, without = external)]
pub(crate) struct DefaultKonst(u8);

pub(crate) const DEFAULT_KONST_ONES: u32 = match DefaultKonst::try_make(7) {
    Ok(value) => value.count_ones(),
    Err(_) => panic!("valid value rejected"),
};

#[typekin::integral(konst = stable_1_97, domain = 1..=100, without = external)]
pub(crate) struct KonstStable(u8);

pub(crate) const KONST_STABLE: KonstStable = match KonstStable::try_make(7) {
    Ok(value) => value,
    Err(_) => panic!("valid value rejected"),
};

#[typekin::integral(konst = none)]
pub(crate) struct NoKonstMade(u16);

pub(crate) const NO_KONST_MADE: NoKonstMade = NoKonstMade::make(7);

// ==============================================================================

pub struct QualifiedSource(pub(crate) u8);

pub fn qualified_raw(source: QualifiedSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    konst = none,
    friend = crate::fx_integral::qualified_raw(
        crate::fx_integral::QualifiedSource
    ) -> Make,
    domain = self::is_even(_),
)]
pub(crate) struct QualifiedFriend(u8);

pub(crate) struct TrailingSource(pub(crate) u8);

pub(crate) fn trailing_raw(source: TrailingSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    konst = none,
    friend = trailing_raw(TrailingSource) -> [Make,],
    domain = self::is_even(_),
)]
pub(crate) struct TrailingCommaCapabilities(u8);

#[derive(Copy, Clone)]
pub(crate) struct RelSource(pub(crate) u8);

pub(crate) fn rel_raw(source: RelSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    konst = none,
    friend = rel_raw(RelSource) -> [Make, Bit, Rel],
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
    konst = none,
    friend = _(ImplicitSource,) -> [Make,],
    domain = self::is_even(_),
)]
pub(crate) struct ImplicitTrailingComma(u8);

#[typekin::integral(konst = none, friend = _(ImplicitSource))]
pub(crate) struct ImplicitDefault(u8);

#[typekin::integral(konst = none, friend = _(ImplicitSource) -> Math)]
pub(crate) struct ImplicitMath(u8);

#[typekin::integral(
    konst = none,
    friend = ::core::num::NonZeroU8::get(::core::num::NonZeroU8,) -> Make,
)]
pub(crate) struct AbsoluteFriendPaths(u8);

pub(crate) struct CapabilitySource(pub(crate) u8);

pub(crate) fn capability_raw(source: CapabilitySource) -> u8 {
    return source.0;
}

#[typekin::integral(
    konst = none,
    friend = [capability_raw(CapabilitySource) -> [Make, Bit]],
)]
pub(crate) struct MakeBitFriend(u8);

#[typekin::integral(
    konst = none,
    friend = [capability_raw(CapabilitySource) -> Math],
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
    konst = none,
    domain = (1..=4 | 8..10 | ..=0) & self::is_even_i32(_) & self::is_not_minus_fifty(_),
)]
pub(crate) struct ValidationLists(i32);

#[typekin::integral(konst = none, domain = 1..=u32::MAX | u32::MAX..)]
pub(crate) struct ConstantBounds(u32);

#[typekin::integral(
    konst = none,
    domain = 10..=12 | 1..3 | 3..=5 | 6..10,
)]
pub(crate) struct UnorderedDomain(u32);

#[typekin::integral(konst = none, domain = ..0)]
pub(crate) struct BelowZero(i32);

#[typekin::integral(konst = none, domain = ..=0)]
pub(crate) struct AtMostZero(i32);

#[typekin::integral(konst = none, domain = -5..0)]
pub(crate) struct NegativeOpen(i32);

#[typekin::integral(konst = none, domain = -5..0 | 1..)]
pub(crate) struct SplitAroundZero(i32);

#[typekin::integral(konst = none, domain = -10..=-5 | -4..0)]
pub(crate) struct AdjacentNegative(i32);

#[typekin::integral(konst = none, domain = ..=-1 | 0..=5)]
pub(crate) struct UnionWithZero(i32);

#[typekin::integral(konst = none, domain = i32::MIN..0)]
pub(crate) struct FromSignedMinimum(i32);

#[typekin::integral(
    konst = none,
    domain = u32::MIN..=u32::MIN,
    storage = default,
)]
pub(crate) struct UnsignedMinimumOnly(u32);

#[typekin::integral(konst = none, domain = -5..=5, storage = default)]
pub(crate) struct PointerAroundZero(isize);

#[typekin::integral(
    konst = none,
    domain = usize::MIN..=usize::MIN,
    storage = default,
)]
pub(crate) struct PointerMinimumOnly(usize);

pub(crate) const fn opaque(_: u32) -> bool {
    return true;
}

#[typekin::integral(konst = none, domain = self::opaque(_))]
pub(crate) struct CallbackOnly(u32);

#[typekin::integral(konst = none, domain = 2..10 | 100..123)]
pub(crate) struct GappedPositive(u32);

// ==============================================================================

#[typekin::integral(domain = 1..)]
pub(crate) struct HTTPServer(u16);

#[typekin::integral(domain = 1..)]
pub(crate) struct MyURLValue(u16);

#[typekin::integral(domain = 1..)]
pub(crate) struct X509Certificate(u16);

// ==============================================================================

#[typekin::integral(konst = none)]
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
#[typekin::integral(domain = self::is_single_digit(_), with = default_or_panic)]
pub(crate) struct DefaultOrPanicSmall(u8);

/// A callback rejecting zero: `Default` panics.
#[typekin::integral(domain = self::is_odd(_), with = default_or_panic)]
pub(crate) struct DefaultOrPanicOdd(u8);

#[typekin::integral(domain = self::is_single_digit(_))]
pub(crate) struct CallbackWithoutDefault(u8);

/// `konst = nightly`: a `const impl Default`.
#[typekin::integral(konst = nightly, without = external)]
#[derive(Default)]
pub(crate) struct NightlyDefaultCount(u32);

pub(crate) const NIGHTLY_DEFAULT_COUNT: NightlyDefaultCount =
    NightlyDefaultCount::default();

/// `konst = nightly`: the validation of `default_or_panic` runs in a
/// constant.
#[typekin::integral(
    konst = nightly,
    without = external,
    domain = self::is_single_digit(_),
    with = default_or_panic,
)]
pub(crate) struct ConstDefaultOrPanicSmall(u8);

pub(crate) const CONST_DEFAULT_SMALL: ConstDefaultOrPanicSmall =
    ConstDefaultOrPanicSmall::default();

// ==============================================================================

/// A narrow domain in a wide type: every narrow type holding the domain is a
/// lossless target.
#[typekin::integral(konst = none, domain = 0..=9)]
pub(crate) struct WideDigit(u128);

/// A signed domain: signed targets hold it, unsigned ones do not.
#[typekin::integral(konst = none, domain = -100..=100)]
pub(crate) struct SignedPercent(i64);

/// The domain of `WideDigit` with a visible field, which can hold any raw
/// value.
#[typekin::integral(konst = none, domain = 0..=9)]
pub(crate) struct VisibleWideDigit(pub(crate) u128);

/// Neither conversion flag: no primitive converts from it.
#[typekin::integral(without = [into, try_into])]
pub(crate) struct Unconverted(u16);

/// A `sequential` sum of valid values fits `u8`, so a proof would drop its
/// overflow check; the visible field holds any raw value.
#[typekin::sequential(konst = none, domain = 0..=100)]
pub(crate) struct VisibleScore(pub(crate) u8);

/// `&` of valid values is valid by a closure proof; the visible field holds
/// any raw value.
#[typekin::integral(konst = none, domain = 0..=100)]
pub(crate) struct VisibleLevel(pub(crate) u8);

/// A `saturating` divisor of a domain without 0 is never 0; the visible
/// field holds any raw value. Under `checked`, `/` then reports 0.
#[typekin::integral(
    konst = none,
    overlay = [saturating {}, checked {}],
    domain = 1..=100,
    without = non_zero,
)]
pub(crate) struct VisibleCeiling(pub(crate) u8);

#[typekin::integral(konst = none, with = core_ascii)]
pub(crate) struct AsciiByte(u8);

/// Lowercase ASCII letters only: uppercasing leaves the domain.
#[typekin::integral(konst = none, with = core_ascii, domain = 97..=122)]
pub(crate) struct LowerLetter(u8);

#[typekin::integral(konst = none)]
pub(crate) struct PlainByte(u8);
