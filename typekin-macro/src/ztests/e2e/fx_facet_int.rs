use typekin::facet::{
    CoreAscii,
    CoreBits,
    CoreBytes,
    CoreMath,
    CoreWrapping,
    Counter,
    IntoU64,
    SignedCoreBits,
    SignedCoreMath,
    TryIntoPrim,
    UnsignedCoreBits,
    UnsignedCoreMath,
    UnsignedCoreMathNonConst,
};

/// Validated: the facet crate's default methods validate every `Self` result.
#[typekin::integral(
    domain = 1..=1000,
    with = [core_wrapping, core_overflowing],
)]
pub(crate) struct Load(u16);

#[typekin::integral(konst = stable_1_97, domain = 1..=1000, with = external)]
pub(crate) struct PinnedLoad(u16);

/// Signed, and symmetric: `abs` and `signum` are closed over the domain.
#[typekin::integral(domain = -100..=100)]
pub(crate) struct Offset(i32);

/// Unvalidated: every result is valid, but the primitive can still panic.
#[typekin::integral(with = core_wrapping)]
pub(crate) struct Count(u32);

#[typekin::integral(with = core_ascii)]
pub(crate) struct Byte(u8);

/// The lowercase ASCII letters: `to_ascii_uppercase` leaves the domain.
#[typekin::integral(domain = 97..=122, with = core_ascii)]
pub(crate) struct Lower(u8);

/// Narrower than its raw type: `try_into_u8` always succeeds.
#[typekin::integral(domain = 0..=200)]
pub(crate) struct Small(u32);

/// A counter whose successor can leave the domain.
#[typekin::counter(domain = 1..=3)]
pub(crate) struct Ticket(u8);

/// A counter up to the raw type's maximum: `next` cannot leave the domain,
/// only overflow.
#[typekin::counter(domain = 1..)]
pub(crate) struct Serial(u8);

/// Failures are results: the forwards stay inline.
#[typekin::integral(domain = 1..=1000, overlay = checked)]
pub(crate) struct CheckedLoad(u16);

/// The traits of the groups on by default.
pub(crate) fn is_default_groups<T: CoreBits + CoreBytes + CoreMath>() {}

pub(crate) fn is_signed_groups<T: SignedCoreBits + SignedCoreMath>() {}

pub(crate) fn is_unsigned_groups<
    T: UnsignedCoreBits + UnsignedCoreMath + UnsignedCoreMathNonConst,
>() {
}

pub(crate) fn is_wrapping<T: CoreWrapping>() {}

pub(crate) fn is_core_ascii<T: CoreAscii>() {}

pub(crate) fn is_counter<T: Counter>() {}

/// A single lossless target, with no bound on the raw type.
pub(crate) fn to_u64<T: IntoU64>(it: T) -> u64 {
    return it.into_u64();
}

/// `try_into_u8` through the facet crate alone.
pub(crate) fn to_u8<T: TryIntoPrim>(it: T) -> Result<u8, ()> {
    return it.try_into_u8();
}
