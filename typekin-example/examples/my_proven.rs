//! Closure proofs: operations that cannot leave the domain skip their check.
//! They are on by default for every integer. `prove = [...]` lists operations
//! that must be proven: expansion fails with a counterexample otherwise.

// `add` in `prove` would not compile:
// error: `Percent + Percent` is not closed: 1 + 100 = 101 is outside `..=100`
#[typekin::integral(
    domain = ..=100,
    prove = [div, rem, midpoint],
    with = human_readable,
)]
pub struct Percent(u8);

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535, with = human_readable)]
pub struct Port(u16);

// Holes and lenses prove as the intervals their values form:
// `abs in ..=1000` is `-1000..=1000`.
#[typekin::integral(
    domain = abs in ..=1000,
    prove = [div, rem],
    with = human_readable,
)]
pub struct Spread(i32);

// Functions of yours are opaque to typekin's proofs; on a `u8` or `i8`, rustc
// proves the listed operations by checking every valid operand.
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(
    domain = self::is_even(_),
    prove = [add, bitand(u8)],
    with = human_readable,
)]
pub struct Even(u8);

fn main() {
    let half = Percent::try_make(50).unwrap();
    let third = Percent::try_make(33).unwrap();

    // Proven: these compile to the bare `u8` operations.
    let ratio = half / third;
    let middle = half.midpoint(third);

    let ssh = Port::try_make(22).unwrap();
    let dynamic = Port::try_make(50_000).unwrap();

    // `Port | Port` is proven; `Port | u16` still validates.
    let combined = ssh | dynamic;

    let low = Spread::try_make(-1000).unwrap();
    let seven = Spread::try_make(7).unwrap();
    let step = low / seven;

    let six = Even::try_make(6).unwrap();
    let sum = six + six;
    let masked = six & 0b11;

    println!("{} {}", ratio.raw(), middle.raw());
    println!("{}", combined.raw());
    println!("{}", step.raw());
    println!("{} {}", sum.raw(), masked.raw());
}
