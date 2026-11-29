use crate::*;

/// Unsigned `MAX` excluded: stored as `!raw`.
#[typekin::integral(domain = ..=4_294_967_290, with = niche_storage)]
pub(crate) struct Capped(u32);

/// `Capped` in safe code: `NonZeroU32::new` refuses into validation's
/// rejection.
#[typekin::integral(
    domain = ..=4_294_967_290,
    with = niche_storage,
    unsafe_code = deny,
)]
pub(crate) struct SafeCapped(u32);

/// Signed `MIN` excluded: stored as `raw ^ MIN`.
#[typekin::integral(domain = -1000..=1000, with = niche_storage)]
pub(crate) struct Level(i32);

/// Signed `-1` excluded, `MIN` admitted: stored as `!raw`.
#[typekin::integral(domain = !{-1}, with = niche_storage)]
pub(crate) struct Handle(i64);

/// Unsigned with `MAX` admitted: the excluded `7` is moved onto 0.
#[typekin::integral(domain = !{7}, with = niche_storage)]
pub(crate) struct Gapped(u16);

/// Signed with `MIN` and `-1` admitted: the value past the hull, `101`,
/// is moved onto 0.
#[typekin::integral(domain = ..=100, with = niche_storage)]
pub(crate) struct Upto(i8);

/// `usize` whose excluded value differs per pointer width: `!raw` where
/// `MAX` is `65_535` or `4_294_967_295`, the hole `65_535` at 64 bits.
#[typekin::integral(
    domain = !{65_535, 4_294_967_295},
    with = niche_storage,
)]
pub(crate) struct Slot(usize);

/// A generic wrapper on niche storage.
#[typekin::integral(domain = ..=4_294_967_290, with = niche_storage)]
pub(crate) struct Tagged<T>(u32);

/// Niche storage under `enforcement = lax`: the excluded value still
/// cannot be stored.
#[typekin::integral(
    domain = ..=254,
    with = niche_storage,
    enforcement = lax,
)]
pub(crate) struct Loose(u8);

/// A bitflag value type on niche storage, by the opt-in.
#[typekin::bitflag(integral = [domain = ..=3, with = niche_storage])]
#[repr(u8)]
pub(crate) enum Pair {
    Left = 0b01,
    Right = 0b10,
}

/// The bits `value` is stored as.
pub(crate) fn stored_u32(value: Capped) -> u32 {
    // SAFETY: `Capped` is a transparent `NonZeroU32`, whose bits are a
    // `u32`.
    return unsafe { ::core::mem::transmute::<Capped, u32>(value) };
}

/// The bits `value` is stored as.
pub(crate) fn stored_i32(value: Level) -> i32 {
    // SAFETY: `Level` is a transparent `NonZeroI32`.
    return unsafe { ::core::mem::transmute::<Level, i32>(value) };
}

/// The bits `value` is stored as.
pub(crate) fn stored_i64(value: Handle) -> i64 {
    // SAFETY: `Handle` is a transparent `NonZeroI64`.
    return unsafe { ::core::mem::transmute::<Handle, i64>(value) };
}

/// The bits `value` is stored as.
pub(crate) fn stored_u16(value: Gapped) -> u16 {
    // SAFETY: `Gapped` is a transparent `NonZeroU16`.
    return unsafe { ::core::mem::transmute::<Gapped, u16>(value) };
}

/// The bits `value` is stored as.
pub(crate) fn stored_i8(value: Upto) -> i8 {
    // SAFETY: `Upto` is a transparent `NonZeroI8`.
    return unsafe { ::core::mem::transmute::<Upto, i8>(value) };
}

/// The bits `value` is stored as.
pub(crate) fn stored_usize(value: Slot) -> usize {
    // SAFETY: `Slot` is a transparent `NonZeroUsize`.
    return unsafe { ::core::mem::transmute::<Slot, usize>(value) };
}
