//! Proven friendship: with `Within for Source`, rustc proves at compile time
//! that every value of the source lies in the target's domain. `Percent` and
//! `Port` have the `unsafe` overlay: they vouch for their values, so `of` skips
//! validation and compiles to a plain cast. For a source without the overlay,
//! such as `Share`, `of` still checks the value.
//! `Make for Source` validates what the source's domain does not prove: `of`
//! panics on an invalid value, `try_of` returns it: `Some(0)`, because
//! `None` would mean a value that does not fit `u8`.

#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        const_unsigned_bigint_helpers,
        derive_const
    )
)]

#[typekin::integral(domain = ..=100, overlay = unsafe)]
pub struct Percent(u8);

#[typekin::integral(domain = 1..=1023 | 49_152.., overlay = unsafe)]
pub struct Port(u16);

#[typekin::integral(
    domain = ..=255,
    friend = [
        Within for Percent,
        Within for u8,
    ],
)]
pub struct Byte(u16);

#[typekin::integral(
    domain = 1..,
    friend = Within for Port,
)]
pub struct Positive(u16);

// Not every `Percent` is a `Score`, so `Make` validates it.
#[typekin::integral(
    domain = 1..=100,
    friend = Make for Percent,
)]
pub struct Score(u8);

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub struct Share(f32);

#[typekin::ieee_float(
    domain = 0.0..=100.0,
    friend = [
        Within for Percent,
        Within for Share,
    ],
)]
pub struct Level(f64);

fn main() {
    let percent = Percent::try_make(42).unwrap();
    let port = Port::try_make(443).unwrap();

    // Valid by proof: none of these can panic.
    let from_percent = Byte::of(percent);
    let from_u8 = Byte::of(7u8);
    let positive = Positive::of(port);
    let level_from_percent = Level::of(percent);
    let level_from_share = Level::of(Share::try_make(0.5).unwrap());
    // Zero is a `Percent` but no `Score`: `try_of` reports it. `None` would
    // mean a value that does not fit `u8`.
    let zero = Percent::try_make(0).unwrap();
    assert_eq!(Score::try_of(zero).map(Score::raw), Err(Some(0)));
    assert_eq!(Score::try_of(percent).map(Score::raw), Ok(42));

    println!("{} {}", from_percent.raw(), from_u8.raw());
    println!("{}", positive.raw());
    println!("{} {}", level_from_percent.raw(), level_from_share.raw());
}
