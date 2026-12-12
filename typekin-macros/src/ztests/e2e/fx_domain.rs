use crate::*;

#[typekin::integral(domain = (1..12 | 87..) & !{10} & !mul(3))]
pub struct Code(u32);

#[typekin::integral(domain = (-5..12 | 87..) & !{10} & !mul(3))]
pub struct SignedCode(i64);

/// `SignedCode` without `unsafe`: `NonZeroI64::new` builds the storage, and
/// validation's rejection takes the zero it refuses.
#[typekin::integral(
    domain = (-5..12 | 87..) & !{10} & !mul(3),
    friend = _(i64) -> Make,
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
    without = domain_consts,
)]
pub struct Bits(u8);

#[typekin::integral(domain = 8..10 | 2..=4)]
pub struct Unsorted(u16);

#[typekin::integral(domain = 1..5 | 3..10)]
pub struct Overlapping(u16);

#[typekin::integral(domain = ..=65_535)]
pub struct AtMostU16(usize);

#[typekin::integral(domain = 1.., with = non_zero)]
pub struct PositiveNonZero(u8);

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

#[typekin::integral(domain = count_ones in {1}, without = domain_consts)]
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

#[typekin::integral(domain = count_zeros in {16}, without = domain_consts)]
pub struct SixteenZeros(usize);

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct SplitPort(u16);

pub(crate) const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(domain = ..=100, valid = is_even, without = domain_consts)]
pub struct EvenPercent(u8);

#[typekin::integral(
    domain = ..=100,
    friend = self(u8) -> Math,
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
