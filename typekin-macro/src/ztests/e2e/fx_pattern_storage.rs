use crate::*;

/// Pattern storage over `0..=4_294_967_290`: five niches.
#[typekin::integral(
    domain = ..=4_294_967_290,
    storage = pattern,
    with = nightly,
    unsafe = allow,
)]
pub(crate) struct Reading(u32);

/// A signed hull around zero, too wide for automatic enum storage.
#[typekin::integral(
    domain = -1000..=1000,
    storage = pattern,
    with = nightly,
    unsafe = allow,
)]
pub(crate) struct Offset(i16);

/// A hull no enum storage could cover.
#[typekin::integral(
    domain = 10..=1_000_000_000_000,
    storage = pattern,
    with = nightly,
    unsafe = allow,
)]
pub(crate) struct Distance(u64);

/// A hole stays validation's: the pattern type holds the hull.
#[typekin::integral(
    domain = ..=1000 & !{500},
    storage = pattern,
    with = nightly,
    unsafe = allow,
)]
pub(crate) struct Holed(u32);

/// A generic typekin type on pattern storage.
#[typekin::integral(
    domain = 1..=100,
    storage = pattern,
    with = nightly,
    unsafe = allow,
)]
pub(crate) struct Tagged<T>(u8);

/// A constant built through the const `try_make`.
pub(crate) const READING: Reading = match Reading::try_make(7) {
    Ok(it) => it,
    Err(_) => panic!("7 is in the domain"),
};

/// Pattern storage under `konst = nightly`: the hand-written `Clone` and
/// the comparisons are const impls.
#[typekin::integral(
    domain = ..=100,
    storage = pattern,
    with = nightly,
    konst = nightly,
    without = external,
    unsafe = allow,
)]
pub(crate) struct Konstant(u32);

/// A clone compared with its original in const code.
#[allow(clippy::eq_op, reason = "the const `==` itself is under test")]
pub(crate) const KONSTANT_CLONE_EQUAL: bool = {
    let value = match Konstant::try_make(5) {
        Ok(it) => it,
        Err(_) => panic!("5 is in the domain"),
    };
    value == value
};
