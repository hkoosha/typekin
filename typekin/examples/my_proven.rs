//! Closure proofs: operations that cannot leave the domain skip their check.
//! They are on by default for every integer; `without = proven` turns them off,
//! and `overlay = max_proof_budget` gives them more work on large domains.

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

// `/` and `midpoint` never leave `..=100`, so they skip the check. `+` can:
// 1 + 100 is 101, so it validates.
#[typekin::integral(
    domain = ..=100,
)]
pub struct Percent(u8);

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);

// Holes and lenses prove as the intervals their values form:
// `abs in ..=1000` is `-1000..=1000`.
#[typekin::integral(
    domain = abs in ..=1000,
)]
pub struct Spread(i32);

// Typekin can't look into functions of yours. But a `u8` has only 256 values, so
// the compiler tries them all: `+` and `&` always give an even number and skip
// the check. `/` can give an odd one, so it validates. Wider types work too, if
// the rest of their domain admits at most 256 values.
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(
    domain = self::is_even(_),
)]
pub struct Even(u8);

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
    // 6 + 1 and 6 / 2 are odd.
    assert_eq!(six.checked_add(1), None);
    let two = Even::try_make(2).unwrap();
    assert_eq!(six.checked_div(two), None);

    println!("{} {}", ratio.raw(), middle.raw());
    println!("{}", combined.raw());
    println!("{}", step.raw());
    println!("{} {}", sum.raw(), masked.raw());
}
