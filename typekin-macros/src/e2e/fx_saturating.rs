use crate::*;

/// Saturates at `1..=100`; its own primitive is a `Math` friend.
#[typekin::saturating(domain = 1..=100, with = self_friend_math_ops)]
pub(crate) struct Volume(u8);

/// Signed, with `Neg`.
#[typekin::saturating(domain = -50..=50)]
pub(crate) struct Balance(i16);

/// No domain: the primitive's own saturation.
#[typekin::saturating]
pub(crate) struct Lean(i8);

/// No domain, unsigned.
#[typekin::saturating]
pub(crate) struct Tally(u8);

/// A pointer-width domain.
#[typekin::saturating(domain = 1..=1000)]
pub(crate) struct Slots(usize);

/// A bound that is the raw type's maximum at 32-bit pointer width only.
#[typekin::saturating(domain = 1..=4_294_967_295)]
pub(crate) struct WideSlots(usize);

/// `refine` narrows what arithmetic saturates into.
#[typekin::saturating(domain = 0..=100, refine = 10..=90)]
pub(crate) struct Gauge(u8);

/// A quotient below the domain clamps to its least value.
#[typekin::saturating(domain = 10..=100)]
pub(crate) struct Tenths(u8);

/// Admits zero: division by zero panics.
#[typekin::saturating(domain = 0..=100)]
pub(crate) struct Fill(u8);

/// Admits zero; `arithmetic` leaves division by zero to Rust.
#[typekin::saturating(domain = 0..=100, panic_at = arithmetic)]
pub(crate) struct FillArithmetic(u8);

/// Admits zero; `overflow` reports division by zero.
#[typekin::saturating(domain = 0..=100, panic_at = overflow)]
pub(crate) struct FillOverflow(u8);

/// Admits zero; nothing panics.
#[typekin::saturating(domain = 0..=100, panic_at = nothing)]
pub(crate) struct FillNothing(u8);

/// Excludes zero; nothing panics, and no division can fail.
#[typekin::saturating(domain = 1..=100, panic_at = nothing)]
pub(crate) struct VolumeNothing(u8);

/// `strict` tests the divisor itself.
#[typekin::saturating(domain = 0..=100, enforcement = strict)]
pub(crate) struct FillStrict(u8);

/// Const operators.
#[typekin::saturating(konst = nightly, domain = 1..=100)]
pub(crate) struct ConstVolume(u8);

pub(crate) const CONST_LOUD: ConstVolume =
    const_volume!(90) + const_volume!(20);

/// A facet saturates its slots; the root stays `int`.
#[typekin::integral(
    domain = 0..=100,
    facet = saturating { with = self_math },
)]
pub(crate) struct Mixed(u8);

/// `point` after `saturating` keeps the saturating arithmetic.
#[typekin::integral(
    profile = [saturating, point],
    domain = 1..=100,
)]
pub(crate) struct Position(u8);

/// The runtime traits beside saturating operators.
#[typekin::saturating(domain = 1..=100, with = rt)]
pub(crate) struct RtVolume(u8);

pub(crate) fn volume(raw: u8) -> Volume {
    return Volume::try_make(raw).unwrap();
}

pub(crate) fn balance(raw: i16) -> Balance {
    return Balance::try_make(raw).unwrap();
}
