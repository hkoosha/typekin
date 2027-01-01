//! Saturating arithmetic stops at the ends of the domain, not of the
//! primitive: no result is ever rejected, so no operator panics on one.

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

use typekin::prelude::*;

#[typekin::saturating(domain = 1..=100)]
struct Volume(u8);

#[typekin::saturating(domain = -50..=50)]
struct Balance(i16);

fn main() {
    let loud = Volume::try_make(90).unwrap();
    let quiet = Volume::try_make(5).unwrap();
    let step = Volume::try_make(20).unwrap();

    assert_eq!(loud + step, Volume::DOMAIN.max().unwrap());
    assert_eq!(
        quiet - Volume::try_make(10).unwrap(),
        Volume::DOMAIN.min().unwrap()
    );
    assert_eq!((quiet + step).raw(), 25);
    assert_eq!(loud * step, Volume::DOMAIN.max().unwrap());
    assert_eq!((loud / step).raw(), 4);

    // `checked_*` keeps core's meaning: `None` where `+` would saturate.
    assert_eq!(loud.checked_add(step), None);

    let mut volume = quiet;
    volume += step;
    volume *= step;
    assert_eq!(volume, Volume::DOMAIN.max().unwrap());

    let left = Balance::try_make(-40).unwrap();
    let right = Balance::try_make(30).unwrap();
    assert_eq!(left - right, Balance::DOMAIN.min().unwrap());
    assert_eq!(-left + right, Balance::DOMAIN.max().unwrap());
    println!(
        "volume in {}, balance in {}",
        Volume::DOMAIN.domain_dsl().unwrap(),
        Balance::DOMAIN.domain_dsl().unwrap()
    );
}
