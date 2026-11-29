//! Closure proofs: operations that cannot leave the domain skip their check.
//! They are on by default for every integer. `prove = [...]` lists operations
//! that must be proven: expansion fails with a counterexample otherwise.

// `math_add` in `prove` would not compile:
// error: `Percent + Percent` is not closed: 1 + 100 = 101 is outside `..=100`
#[typekin::integral(domain = ..=100, prove = [math_div, math_rem, midpoint])]
pub struct Percent(u8);

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);

// Holes and lenses prove as the intervals their values form:
// `abs in ..=1000` is `-1000..=1000`.
#[typekin::integral(domain = abs in ..=1000, prove = [math_div, math_rem])]
pub struct Spread(i32);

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

    println!("{} {}", ratio.raw(), middle.raw());
    println!("{}", combined.raw());
    println!("{}", step.raw());
}
