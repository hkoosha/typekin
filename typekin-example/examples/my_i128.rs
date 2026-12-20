#![allow(dead_code)]
#![feature(const_cmp)]
#![feature(const_trait_impl)]
#![feature(const_ops)]
#![feature(const_convert)]
#![feature(const_clone)]
#![feature(const_destruct)]
#![feature(derive_const)]

#[typekin::integral(konst = nightly, without = external, with = human_readable)]
pub struct MyU128(i128);

fn main() {
    let lhs = 0b1101i128;
    let rhs = 0b0110i128;

    let lhs = MyU128::of(lhs);
    let rhs = MyU128::of(rhs);
    println!("{:?}", lhs + rhs);
}
