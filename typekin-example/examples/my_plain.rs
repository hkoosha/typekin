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
pub struct MyPlain(i64);

fn main() {
    println!("{:?}", MyPlain::make(123));
}
