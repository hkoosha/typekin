//! Closure proofs: operations that cannot leave the domain skip their check.
//! They are on by default for every integer. `prove = [...]` lists operations
//! that must be proven: expansion fails with a counterexample otherwise.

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

use typekin::prelude::*;

// `add` in `prove` would not compile:
// error: `Percent + Percent` is not closed: 1 + 100 = 101 is outside `..=100`
#[typekin::integral(
    domain = ..=100,
    prove = [div, rem, midpoint],
)]
pub struct Percent(u8);

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);

// Holes and lenses prove as the intervals their values form:
// `abs in ..=1000` is `-1000..=1000`.
#[typekin::integral(
    domain = abs in ..=1000,
    prove = [div, rem],
)]
pub struct Spread(i32);

// Functions of yours are opaque to typekin's proofs. Where there are at most
// 256 values to try, rustc proves the listed operations by checking every
// valid operand: every value of a `u8` or `i8`,
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(
    domain = self::is_even(_),
    prove = [add, bitand(u8)],
)]
pub struct Even(u8);

// or the values the rest of the domain admits: here 251 multiples of 4.
const fn is_sparse(value: u16) -> bool {
    return value.count_ones() <= 4;
}

#[typekin::integral(
    domain = ..=1000 & mul(4) & self::is_sparse(_),
    prove = bitand,
)]
pub struct Slots(u16);

fn main() {
    let half = Percent::try_make(50).unwrap();
    let third = Percent::try_make(33).unwrap();

    // Proven: these compile to the bare `u8` operations.
    let ratio = half / third;
    let middle = half.midpoint(third);
    assert_eq!(half.checked_div(third), Some(ratio));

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

    let wide = Slots::try_make(960).unwrap();
    let narrow = Slots::try_make(520).unwrap();
    let shared = wide & narrow;

    println!("{} {}", ratio.raw(), middle.raw());
    println!("{}", combined.raw());
    println!("{}", step.raw());
    println!("{} {}", sum.raw(), masked.raw());
    println!("{}", shared.raw());
}
