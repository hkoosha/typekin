#![allow(dead_code)]
#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        derive_const
    )
)]

#[typekin::integral(without = external)]
pub struct MyU128(i128);

fn main() {
    let lhs = 0b1101i128;
    let rhs = 0b0110i128;

    let lhs = MyU128::of(lhs);
    let rhs = MyU128::of(rhs);
    println!("{:?}", lhs + rhs);
}
