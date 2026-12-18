//! `without = rt` generates the methods and operators here. This also works
//! with `typekin`'s default features disabled, without `typekin-rt`.

#[typekin::integral(
    without = rt,
    with = human_readable,
    friend = MyFriend::my_conv(MyFriend) -> Make,
)]
pub struct MyU32WithoutRt(u32);

#[derive(Copy, Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

const ONES: u32 = MyU32WithoutRt::make(0b1101).count_ones();

fn main() {
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32WithoutRt::of(lhs);
    let rhs = MyU32WithoutRt::of(rhs);
    assert_eq!(ONES, 3);
    assert_eq!(MyU32WithoutRt::of(MyFriend(3)), rhs);
    assert_eq!(lhs.checked_add(rhs).map(MyU32WithoutRt::raw), Some(19));

    let range = (1..4)
        .map(MyU32WithoutRt::make)
        .map(MyU32WithoutRt::raw)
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
