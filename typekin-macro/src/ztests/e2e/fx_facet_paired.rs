//! The same declarations inline and in the default facet mode (ADR 0041).
//! Compare their results and errors, not their token streams.

/// A domain-specialized operation: `&` and `|` closed over `..=127`
/// (`prove`), so their bodies skip validation, and the facet overrides its
/// default with the inline body (`Placement::FacetOverride`).
#[typekin::integral(domain = ..=127, prove = [bitand, bitor], without = external)]
pub(crate) struct Mask(u8);

#[typekin::integral(domain = ..=127, prove = [bitand, bitor])]
pub(crate) struct FacetMask(u8);

/// A reporting operator (`checked`): `Result<T, Option<Raw>>`, `Some` for an
/// invalid result and `None` where there is none.
#[typekin::integral(overlay = checked, domain = 1..=100, without = external)]
pub(crate) struct Score(u8);

#[typekin::integral(overlay = checked, domain = 1..=100)]
pub(crate) struct FacetScore(u8);

/// A friend operand: `Bonus` converts through its seal.
#[typekin::integral(domain = ..=10)]
pub(crate) struct Bonus(u8);

#[typekin::integral(domain = ..=100, without = external, friend = _(Bonus) -> Math)]
pub(crate) struct Total(u8);

#[typekin::integral(domain = ..=100, friend = _(Bonus) -> Math)]
pub(crate) struct FacetTotal(u8);

/// A raw output (`produce = u8`): `+` returns the primitive, so there is no
/// `AddAssign`, on either backend.
#[typekin::integral(domain = 1..=100, produce = u8, without = external)]
pub(crate) struct Raw(u8);

#[typekin::integral(domain = 1..=100, produce = u8)]
pub(crate) struct FacetRaw(u8);

/// `Mask` and `FacetMask` of the same raw value.
pub(crate) fn masks(raw: u8) -> (Mask, FacetMask) {
    return (
        Mask::try_make(raw).unwrap(),
        FacetMask::try_make(raw).unwrap(),
    );
}

/// `Score` and `FacetScore` of the same raw value.
pub(crate) fn scores(raw: u8) -> (Score, FacetScore) {
    return (
        Score::try_make(raw).unwrap(),
        FacetScore::try_make(raw).unwrap(),
    );
}
