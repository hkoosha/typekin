//! Two domains: `domain` is what other types see, `refine` what this type
//! accepts. Validation, proofs, and storage follow `refine`; `Within`
//! targets, `into_*` conversions, `prove`, and the "Cannot fail validation"
//! doc lines follow `domain`, so narrowing `refine` never breaks them.

// `refine = 50..=150` would not compile:
// error: `refine` is not within `domain`: 101 is outside `..=100`
#[typekin::integral(domain = ..=100, refine = ..=63, with = human_readable)]
pub struct Volume(u8);

// `refine` excludes zero: `NonZero` storage, so `Option<Level>` is two
// bytes where `..=1000` alone would need four. `&` can reach zero, so its
// results are validated.
#[typekin::integral(domain = ..=1000, refine = 1..=1000, with = human_readable)]
pub struct Level(u16);

// A `valid` callback in `refine` narrows what the type accepts, not what it
// publishes: unlike a root `valid`, it leaves `Within` targets the form of
// `2..=100`. `MIN` and `MAX` cannot be found through a callback.
#[typekin::integral(
    with = human_readable,
    domain = 2..=100,
    refine = [valid = is_prime],
    without = domain_consts,
)]
pub struct Prime(u8);
// The `refine` set may reach outside `domain` where its callbacks reject
// what lies there: `cargo check` evaluates a constant calling `is_prime` on
// 0 and 1. A callback accepting 0 would fail it:
// error: SmallPrime: refine not within domain: value not in 2..=100
// accepted by is_even: 0
#[typekin::integral(
    with = human_readable,
    domain = 2..=100,
    refine = [domain = ..=50, valid = is_prime],
    without = domain_consts,
)]
pub struct SmallPrime(u8);

const fn is_prime(raw: u8) -> bool {
    if raw < 2 {
        return false;
    }
    let mut divisor = 2;
    while divisor <= raw / divisor {
        if raw.is_multiple_of(divisor) {
            return false;
        }
        divisor += 1;
    }
    return true;
}

// Proven against the published `..=100` and `2..=100`, not `..=63` or the
// primes: still compiles after `Volume` or `Prime` narrows further.
// `domain = ..=63` here would be refuted.
#[typekin::integral(
    with = human_readable,
    domain = ..=100,
    friend = [_(Volume) -> Within, _(Prime) -> Within],
)]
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

    // 4 lies in `domain` but `is_prime` rejects it: the message names both.
    assert_eq!(Prime::try_make(4).map(Prime::raw), Err(4));
    let seven = Prime::try_make(7).unwrap();
    // `Prime::of(4)` would panic with
    // "Prime: value not in 2..=100 or rejected by is_prime".
    assert_eq!(SmallPrime::try_make(53).map(SmallPrime::raw), Err(53));

    println!("{}", Percent::of(mixed).raw());
    println!("{}", Percent::of(seven).raw());
    assert_eq!(size_of::<Option<Level>>(), 2);
}
