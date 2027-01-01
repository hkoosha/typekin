//! The default mode implements the facet traits. The prelude brings
//! methods such as `checked_add` into scope; operators need no import.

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
    mapped = Make for MyFriend::my_conv(MyFriend),
)]
pub struct MyU32WithFacet(u32);

#[derive(Copy, Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

// Without typekin's `nightly` feature, `const` methods remain inherent, just
// as in `my_facet_no`.
const ONES: u32 = MyU32WithFacet::make(0b1101).count_ones();
const HIGH_BYTE: u8 = MyU32WithFacet::make(0x1234_5678).byte3();

fn main() {
    assert_eq!(ONES, 3);
    assert_eq!(HIGH_BYTE, 0x12);
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32WithFacet::of(lhs);
    let rhs = MyU32WithFacet::of(rhs);
    // Automatic widening, self and a custom conversion share one protocol.
    assert_eq!(MyU32WithFacet::of(13_u8), lhs);
    assert_eq!(MyU32WithFacet::of(lhs), lhs);
    assert_eq!(MyU32WithFacet::of(MyFriend(3)), rhs);
    assert_eq!(lhs.checked_add(rhs).map(MyU32WithFacet::raw), Some(19));

    let range = (1..4)
        .map(MyU32WithFacet::make)
        .map(MyU32WithFacet::raw)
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
