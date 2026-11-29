//! Two domains: `domain` is what other types see, `refine` what this type
//! accepts. Validation, proofs, and storage follow `refine`; `Within`
//! targets, `into_*` conversions, `prove`, and the "Cannot fail validation"
//! doc lines follow `domain`, so narrowing `refine` never breaks them.

// `refine = 50..=150` would not compile:
// error: `refine` is not within `domain`: 101 is outside `..=100`
#[typekin::integral(domain = ..=100, refine = ..=63)]
pub struct Volume(u8);

// `refine` excludes zero: `NonZero` storage, so `Option<Level>` is two
// bytes where `..=1000` alone would need four. `&` can reach zero, so its
// results are validated.
#[typekin::integral(domain = ..=1000, refine = 1..=1000)]
pub struct Level(u16);

// Proven against the published `..=100`, not `..=63`: still compiles after
// `Volume` narrows further. `domain = ..=63` here would be refuted.
#[typekin::integral(domain = ..=100, friend = _(Volume) -> Within)]
pub struct Percent(u8);

fn main() {
    // The catch: `..=100` admits 64, `refine` does not.
    assert_eq!(Volume::try_make(64).map(Volume::raw), Err(64));

    // `|` stays inside `..=63`: proven, so not validated.
    let quiet = Volume::try_make(42).unwrap();
    let loud = Volume::try_make(21).unwrap();
    let mixed = quiet | loud;

    let one = Level::try_make(1).unwrap();
    let two = Level::try_make(2).unwrap();
    // `one & two` is 0, outside `1..=1000`: it would panic with
    // "Level: value not in 1..=1000".
    assert_eq!(one.checked_bitand(two), None);

    println!("{}", Percent::of(mixed).raw());
    assert_eq!(size_of::<Option<Level>>(), 2);
}
