use crate::*;

#[typekin::integral(domain = (1..12 | 87..) & !{10} & !mul(3))]
pub struct Code(u32);

#[typekin::integral(domain = (-5..12 | 87..) & !{10} & !mul(3))]
pub struct SignedCode(i64);

/// `SignedCode` without `unsafe`: `NonZeroI64::new` builds the storage, and
/// validation's rejection takes the zero it refuses.
#[typekin::integral(
    domain = (-5..12 | 87..) & !{10} & !mul(3),
    friend = Make for i64,
    unsafe_code = deny,
)]
pub struct DeniedSignedCode(i64);

#[typekin::integral(domain = !{0})]
pub struct NotZero(u16);

#[typekin::integral(domain = is_positive)]
pub struct Positive(i32);

#[typekin::integral(domain = mul(2) | 100..=200, storage = default)]
pub struct EvenOrBand(u8);

#[typekin::integral(domain = (abs in ..=100) & !mul(7))]
pub struct SmallNotSeven(i8);

#[typekin::integral(
    domain = (count_ones in {1}) | (rem_euclid(16) in {3}),
)]
pub struct Bits(u8);

#[typekin::integral(domain = 8..10 | 2..=4)]
pub struct Unsorted(u16);

#[typekin::integral(domain = 1..5 | 3..10)]
pub struct Overlapping(u16);

#[typekin::integral(domain = ..=65_535)]
pub struct AtMostU16(usize);

#[typekin::integral(domain = ..5 | 10.. & ..20)]
pub struct AndOverOr(u32);

#[typekin::integral(domain = (..5 | 10..) & ..20)]
pub struct GroupedOr(u32);

#[typekin::integral(domain = !(3..6))]
pub struct OutsideBand(u32);

#[typekin::integral(domain = !is_power_of_two)]
pub struct NotPowerOfTwo(u32);

#[typekin::integral(domain = ..-5)]
pub struct BelowMinusFive(i32);

#[typekin::integral(domain = 87..|{1})]
pub struct OneOrHigh(u32);

#[typekin::integral(domain = !{-5})]
pub struct NotMinusFive(i32);

#[typekin::integral(domain = (1..5))]
pub struct GroupedRange(u32);

#[typekin::integral(domain = abs in 2..5)]
pub struct AbsBand(i32);

#[typekin::integral(domain = ..=70_000)]
pub struct PointerLimit(usize);

#[typekin::integral(domain = count_ones in {1})]
pub struct SingleBit(u16);

/// The values with three to five binary digits above the leading one.
#[typekin::integral(domain = ilog2 in 3..=5)]
pub struct Magnitude(u16);

/// Every value whose `ilog2` is not 0: zero has none, so it is admitted.
#[typekin::integral(domain = ilog2 !in {0})]
pub struct NotOne(u8);

/// `!in` over a range complements `in` as `!in {..}` does: zero is admitted.
#[typekin::integral(domain = ilog2 !in 1..=2)]
pub struct OutsideTwoToSeven(u8);

/// Zero lies in the domain: `abs_diff(5)` of zero is 5, no multiple of 3.
#[typekin::integral(domain = abs_diff(5) in !mul(3))]
pub struct OffThree(u8);

#[typekin::integral(domain = count_zeros in {16})]
pub struct SixteenZeros(usize);

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct SplitPort(u16);

pub(crate) const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(domain = ..=100 & self::is_even(_))]
pub struct EvenPercent(u8);

#[typekin::integral(
    domain = ..=100,
    friend = Math for u8,
    prove = [div, div(u8), rem, midpoint, isqrt],
)]
pub struct ProvenPercent(u8);

#[typekin::integral(domain = mul(3), prove = neg)]
pub struct Triple(i32);

/// A lens domain: its values are the interval `-1000..=1000`.
#[typekin::integral(domain = abs in ..=1000, prove = [div, rem])]
pub struct Spread(i32);

/// A domain with a hole: its values are two intervals.
#[typekin::integral(domain = ..=100 & !{50}, prove = isqrt)]
pub struct HoledPercent(u8);

/// Multiples of 3 with checked arithmetic: sums, differences, and products
/// stay multiples where they do not overflow (ADR 0005 E17, E18).
#[typekin::sequential(
    domain = mul(3),
    with = core_strict,
    prove = [add, sub, strict_mul],
)]
pub struct CheckedTriple(u8);

/// Multiples of 4 with wrapping arithmetic: 4 divides 256, so wrapped sums,
/// differences, and products stay multiples (E20).
#[typekin::integral(
    domain = mul(4),
    with = core_wrapping,
    prove = [add, sub, mul, wrapping_add, wrapping_sub, wrapping_mul],
)]
pub struct Quad(u8);

/// Multiples of 16: the low four bits stay clear under the bit operators
/// and `<<` (ADR 0005 E22-E24).
#[typekin::integral(domain = mul(16), prove = [bitand, bitor, bitxor, shl])]
pub struct Sixteenths(u8);

/// Zero and the values from 16 with every tenth one left out: 25 pieces,
/// over the proof's work, so `prove` widens them (ADR 0005 E27); products of
/// two nonzero values overflow.
#[typekin::sequential(
    domain = {0} | 16.. & !{20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130,
        140, 150, 160, 170, 180, 190, 200, 210, 220, 230, 240, 250},
    with = core_strict,
    prove = [strict_mul],
)]
pub struct SparseHigh(u8);

pub(crate) const fn is_odd(value: i8) -> bool {
    return value % 2 != 0;
}

pub(crate) const fn is_large(value: u8) -> bool {
    return value >= 100;
}

/// Even values under a callback, opaque to typekin's proofs: wrapped sums,
/// differences, products, `&` with any `u8`, and `<<` stay even, which
/// rustc proves by enumeration (ADR 0005).
#[typekin::integral(
    domain = self::is_even(_),
    prove = [add, sub, mul, bitand(u8), shl],
    without = external,
)]
pub struct EnumeratedEven(u8);

/// Odd values: products and negations stay odd.
#[typekin::integral(domain = self::is_odd(_), prove = [mul, neg])]
pub struct EnumeratedOdd(i8);

/// Checked arithmetic under a callback: sums of values from 100 stay there
/// where they do not overflow, which has no result.
#[typekin::sequential(domain = self::is_large(_), prove = add)]
pub struct EnumeratedLarge(u8);

/// A generic type, proven where a constructor is instantiated.
#[typekin::integral(domain = self::is_even(_), prove = bitand(u8))]
pub struct EnumeratedTagged<T>(u8);

/// The same enumeration with facet operator dispatch.
#[typekin::integral(domain = self::is_even(_), prove = [add, bitand(u8)])]
pub struct EnumeratedEvenFacet(u8);

pub(crate) const fn is_not_fifty(value: i16) -> bool {
    return value % 100 != 50 && value % 100 != -50;
}

/// A wider type whose domain admits 201 values without the callback, so
/// rustc proves by trying them (ADR 0005): the callback is symmetric, so
/// negations stay valid.
#[typekin::integral(
    domain = -1000..=1000 & mul(10) & self::is_not_fifty(_),
    prove = neg,
)]
pub struct EnumeratedTens(i16);

pub(crate) const fn is_even_word(value: u32) -> bool {
    return value % 2 == 0;
}

/// Even values up to 255 in a `u32`: `&` and `%` stay even and in range.
#[typekin::integral(domain = ..=255 & self::is_even_word(_), prove = [bitand, rem])]
pub struct EnumeratedEvenWord(u32);
