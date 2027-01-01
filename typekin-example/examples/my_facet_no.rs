//! `without = external` generates the methods and operators here. This also works
//! with `typekin`'s default features disabled, without `typekin-facet`.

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

#[typekin::integral(
    without = external,
    mapped = Make for MyFriend::my_conv(MyFriend),
)]
pub struct MyU32WithoutFacet(u32);

#[derive(Copy, Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

const ONES: u32 = MyU32WithoutFacet::make(0b1101).count_ones();

fn main() {
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32WithoutFacet::of(lhs);
    let rhs = MyU32WithoutFacet::of(rhs);
    assert_eq!(ONES, 3);
    assert_eq!(MyU32WithoutFacet::of(MyFriend(3)), rhs);
    assert_eq!(lhs.checked_add(rhs).map(MyU32WithoutFacet::raw), Some(19));

    let range = (1..4)
        .map(MyU32WithoutFacet::make)
        .map(MyU32WithoutFacet::raw)
        .collect::<Vec<_>>();
    assert_eq!(
        range,
        [
            1,
            2,
            3
        ]
    );

    println!("{:?}", lhs + rhs);
}
