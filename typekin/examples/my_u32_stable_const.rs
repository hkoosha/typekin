//! By default, everything that typekin's minimum Rust version can call in a
//! constant is `const`. Operators and `of` need const traits, so they are only
//! `const` with typekin's `nightly` feature, as in `my_facet_nightly`. Use
//! `without = konst`, as in `my_u32_non_const`, for a runtime validator.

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

#[typekin::integral(
    mapped = Make for MyFriend::my_conv(MyFriend)
)]
pub struct MyU32(u32);

#[derive(Clone, Copy)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

const LHS: MyU32 = MyU32::make(0b1101);
const ROTATED: MyU32 = LHS.rotate_left(1);
const SHIFTED: MyU32 = LHS.funnel_shl(MyU32::make(1 << 31), 1);

fn main() {
    assert_eq!(ROTATED.raw(), 0b11010);
    // The freed bit comes from the top of the second value.
    assert_eq!(SHIFTED.raw(), 0b11011);
    let rhs = MyU32::of(0b0110u32);

    assert_eq!(LHS.checked_add(rhs).map(MyU32::raw), Some(19));
    println!("{}", (LHS + rhs).raw());
}
