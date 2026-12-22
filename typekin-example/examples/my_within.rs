//! Proven friendship: `_(Source) -> Within` builds the target without
//! validation, because rustc proves at compile time that every value of the
//! source lies in the target's domain. `of` compiles to a plain cast.
//! A friend that is no typekin type proves itself `via` a typekin type it
//! converts into. A `typekin` friend validates only what its source's domain
//! does not imply; `try_of` returns what `of` would panic on.

#[typekin::integral(domain = ..=100, with = human_readable)]
pub struct Percent(u8);

#[typekin::integral(domain = 1..=1023 | 49_152.., with = human_readable)]
pub struct Port(u16);

/// No typekin type: it converts into a `Percent`.
pub struct Reading(pub u8);

impl From<Reading> for Percent {
    fn from(it: Reading) -> Self {
        return Percent::try_make(it.0.min(100)).unwrap();
    }
}

// Typekin types and primitives alike; `u16` would not compile:
// error: u16 not within Byte: value not in ..=255: 256
// `Reading` converts into `Percent`, whose domain stands for its own.
#[typekin::integral(
    with = human_readable,
    domain = ..=255,
    friend = [
        _(Percent) -> Within,
        _(u8) -> Within,
        _(Reading) via Percent -> Within,
    ],
)]
pub struct Byte(u16);

// `_(Byte) -> Within` would not compile:
// error: Byte not within Positive: value not in 1..: 0
#[typekin::integral(
    domain = 1..,
    friend = _(Port) -> Within,
    with = human_readable,
)]
pub struct Positive(u16);

// `Percent`'s domain implies `..=100`; only `1..` is still checked.
#[typekin::integral(
    domain = 1..=100,
    friend = typekin _(Percent) -> Make,
    with = human_readable,
)]
pub struct Score(u8);

fn main() {
    let percent = Percent::try_make(42).unwrap();
    let port = Port::try_make(443).unwrap();

    // No validation and no panic path: each is the bare conversion.
    let from_percent = Byte::of(percent);
    let from_u8 = Byte::of(7u8);
    let positive = Positive::of(port);
    // Validation is `Percent`'s, inside the user's `From`.
    let from_reading = Byte::of(Reading(180));
    // Zero is a `Percent` but no `Score`: `try_of` reports it.
    let zero = Percent::try_make(0).unwrap();
    assert_eq!(Score::try_of(zero).map(Score::raw), Err(0));
    assert_eq!(Score::try_of(percent).map(Score::raw), Ok(42));

    println!("{} {}", from_percent.raw(), from_u8.raw());
    println!("{} {}", positive.raw(), from_reading.raw());
}
