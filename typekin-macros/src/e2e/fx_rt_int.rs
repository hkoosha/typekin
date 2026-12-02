use typekin::rt::{
    Bounded,
    CoreAscii,
    CoreInt,
    Counter,
    SignedCoreInt,
    TryIntoPrim,
    Typekin,
    UnsignedCoreInt,
    UnsignedCoreIntNonConst,
};

/// Validated: the runtime's default methods validate every `Self` result.
#[typekin::integral(domain = 1..=1000, with = rt)]
pub(crate) struct Load(u16);

/// Signed, and symmetric: `abs` and `signum` are closed over the domain.
#[typekin::integral(domain = -100..=100, with = rt)]
pub(crate) struct Offset(i32);

/// Unvalidated: every result is valid, but the primitive can still panic.
#[typekin::integral(with = rt)]
pub(crate) struct Count(u32);

#[typekin::integral(with = [rt, core_ascii])]
pub(crate) struct Byte(u8);

/// The lowercase ASCII letters: `to_ascii_uppercase` leaves the domain.
#[typekin::integral(domain = 97..=122, with = [rt, core_ascii])]
pub(crate) struct Lower(u8);

/// Narrower than its raw type: `try_into_u8` always succeeds.
#[typekin::integral(domain = 0..=200, with = rt)]
pub(crate) struct Small(u32);

/// A counter whose successor can leave the domain.
#[typekin::counter(domain = 1..=3, with = rt)]
pub(crate) struct Ticket(u8);

/// A counter up to the raw type's maximum: `next` cannot leave the domain,
/// only overflow.
#[typekin::counter(domain = 1.., with = rt)]
pub(crate) struct Serial(u8);

/// `strict` prechecks rustc's failures: the forwards stay inline.
#[typekin::integral(domain = 1..=1000, enforcement = strict, with = rt)]
pub(crate) struct StrictLoad(u16);

/// Failures are results: the forwards stay inline.
#[typekin::integral(domain = 1..=1000, panic_at = arithmetic, with = rt)]
pub(crate) struct CheckedLoad(u16);

/// `lax` validates only with debug assertions: the forwards stay inline,
/// and `without` removes one of them.
#[typekin::integral(
    domain = 1..=1000,
    enforcement = lax,
    with = rt,
    without = fn_count_ones,
)]
pub(crate) struct LaxLoad(u16);

pub(crate) fn is_core_int<T: CoreInt>() {}

pub(crate) fn is_signed_core_int<T: SignedCoreInt>() {}

pub(crate) fn is_unsigned_core_int<
    T: UnsignedCoreInt + UnsignedCoreIntNonConst,
>() {
}

pub(crate) fn is_core_ascii<T: CoreAscii>() {}

pub(crate) fn is_counter<T: Counter>() {}

/// `try_into_u8` through the runtime alone.
pub(crate) fn to_u8<T: TryIntoPrim>(it: T) -> Result<u8, ()> {
    return it.try_into_u8();
}

/// The raw ends of any wrapper's published domain, through the runtime
/// alone.
pub(crate) fn span<T: Bounded>() -> (T::Raw, T::Raw) {
    return (Typekin::raw(T::MIN), Typekin::raw(T::MAX));
}
