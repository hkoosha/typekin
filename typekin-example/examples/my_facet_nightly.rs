//! With typekin's `nightly` feature, the facet traits are implemented as
//! `const impl`s, and operators work in constants. Run with `cargo +nightly
//! run -p typekin-example --features nightly --example my_facet_nightly`.

#![feature(const_clone)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_destruct)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(derive_const)]

use typekin::prelude::*;

#[typekin::integral]
pub struct MyU32(u32);

// Generic callers can use the facet module in a constant, too.
const fn widen<T: [const] IntoU64>(value: T) -> u64 {
    return value.into_u64();
}

const LHS: MyU32 = MyU32::of(0b1101_u8);
const RHS: MyU32 = MyU32::of(0b0110_u8);
const SUM: u64 = widen(LHS + RHS);
const OVERFLOW: Option<MyU32> = LHS.checked_add(u32::MAX);

fn main() {
    assert_eq!(SUM, 19);
    assert_eq!(OVERFLOW, None);
    println!("{SUM}");
}
