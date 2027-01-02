#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        derive_const
    )
)]

use std::collections::BTreeSet;

use typekin::prelude::*;

/// `normalized_float` rejects NaN and stores `-0.0` as `+0.0`, so `Unit` is
/// totally ordered: `Eq`, `Ord`, and `Hash` are generated. Queries the
/// domain decides, such as `is_nan` and `is_finite`, return constants.
#[typekin::normalized_float(domain = 0.0..=1.0, overlay = display)]
pub struct Unit(f64);

fn main() {
    assert!(Unit::try_make(f64::NAN).is_err());
    assert!(Unit::try_make(1.5).is_err());

    let half = Unit::try_make(0.5).unwrap();
    let quarter = Unit::try_make(0.25).unwrap();
    assert_eq!(half.max(quarter), half);
    assert!(half.is_finite());

    let set = [
        half,
        quarter,
        half,
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    assert_eq!(set.len(), 2);

    // `-0.0` is stored as `+0.0`: equal values have equal bits.
    assert!(Unit::try_make(-0.0).unwrap().raw().is_sign_positive());

    // The domain as constants: its smallest and largest valid values.
    assert_eq!(Unit::DOMAIN.min().unwrap().raw(), 0.0);
    assert_eq!(Unit::DOMAIN.max().unwrap().raw(), 1.0);
    assert_eq!(Unit::DOMAIN.domain_dsl().unwrap(), "0.0..=1.0");

    println!("{half:.2} {quarter}");
}
