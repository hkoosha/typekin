//! Saturating arithmetic stops at the ends of the domain, not of the
//! primitive: no result is ever rejected, so no operator panics on one.

#[typekin::saturating(domain = 1..=100, with = human_readable)]
struct Volume(u8);

#[typekin::saturating(domain = -50..=50, with = human_readable)]
struct Balance(i16);

fn main() {
    let loud = Volume::try_make(90).unwrap();
    let quiet = Volume::try_make(5).unwrap();
    let step = Volume::try_make(20).unwrap();

    assert_eq!(loud + step, Volume::MAX);
    assert_eq!(quiet - Volume::try_make(10).unwrap(), Volume::MIN);
    assert_eq!((quiet + step).raw(), 25);
    assert_eq!(loud * step, Volume::MAX);
    assert_eq!((loud / step).raw(), 4);

    // `checked_*` keeps core's meaning: `None` where `+` would saturate.
    assert_eq!(loud.checked_add(step), None);

    let mut volume = quiet;
    volume += step;
    volume *= step;
    assert_eq!(volume, Volume::MAX);

    let left = Balance::try_make(-40).unwrap();
    let right = Balance::try_make(30).unwrap();
    assert_eq!(left - right, Balance::MIN);
    assert_eq!(-left + right, Balance::MAX);
    println!(
        "volume in {}, balance in {}",
        Volume::DOMAIN,
        Balance::DOMAIN
    );
}
