#[typekin::integral(
    with = [rt, human_readable],
    friend = MyFriend::my_conv(MyFriend) -> Make,
)]
pub struct MyU32WithRt(u32);

#[derive(Copy, Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

// Bit-part reads remain inherent and stable-const, even without the prelude.
const HIGH_BYTE: u8 = MyU32WithRt::make(0x1234_5678).byte3();

fn main() {
    assert_eq!(HIGH_BYTE, 0x12);
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32WithRt::of(lhs);
    let rhs = MyU32WithRt::of(rhs);
    // Automatic widening, self and a custom conversion share one protocol.
    assert_eq!(MyU32WithRt::of(13_u8), lhs);
    assert_eq!(MyU32WithRt::of(lhs), lhs);
    assert_eq!(MyU32WithRt::of(MyFriend(3)), rhs);

    let range = (1..4)
        .map(MyU32WithRt::make)
        .map(MyU32WithRt::raw)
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
