//! The same declarations inline and with `with = rt`, where the two
//! backends diverge in code (ADR 0038, ADR 0020's `Placement`): the tests
//! compare their results and errors, not their token streams.

/// A domain-specialized operation: `&` and `|` closed over `..=127`
/// (`prove`), so their bodies skip validation, and the runtime overrides its
/// default with the inline body (`Placement::RuntimeOverride`).
#[typekin::integral(domain = ..=127, prove = [bitand, bitor])]
pub(crate) struct Mask(u8);

#[typekin::integral(domain = ..=127, prove = [bitand, bitor], with = rt)]
pub(crate) struct RtMask(u8);

/// A reporting operator (`checked`): `Result<T, Option<Raw>>`, `Some` for an
/// invalid result and `None` where there is none.
#[typekin::integral(profile = checked, domain = 1..=100)]
pub(crate) struct Score(u8);

#[typekin::integral(profile = checked, domain = 1..=100, with = rt)]
pub(crate) struct RtScore(u8);

/// A friend operand: `Bonus` converts through its seal.
#[typekin::integral(domain = ..=10)]
pub(crate) struct Bonus(u8);

#[typekin::integral(domain = ..=100, friend = _(Bonus) -> Math)]
pub(crate) struct Total(u8);

#[typekin::integral(domain = ..=100, friend = _(Bonus) -> Math, with = rt)]
pub(crate) struct RtTotal(u8);

/// A raw output (`produce = u8`): `+` returns the primitive, so there is no
/// `AddAssign`, on either backend.
#[typekin::integral(domain = 1..=100, produce = u8)]
pub(crate) struct Raw(u8);

#[typekin::integral(domain = 1..=100, produce = u8, with = rt)]
pub(crate) struct RtRaw(u8);

/// `Mask` and `RtMask` of the same raw value.
pub(crate) fn masks(raw: u8) -> (Mask, RtMask) {
    return (Mask::try_make(raw).unwrap(), RtMask::try_make(raw).unwrap());
}

/// `Score` and `RtScore` of the same raw value.
pub(crate) fn scores(raw: u8) -> (Score, RtScore) {
    return (
        Score::try_make(raw).unwrap(),
        RtScore::try_make(raw).unwrap(),
    );
}
