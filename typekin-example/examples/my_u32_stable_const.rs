#[typekin::integral(
    with = human_readable,
    friend = MyFriend::my_conv(MyFriend) -> Make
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
const ONES: u32 = LHS.count_ones();

fn main() {
    assert_eq!(ONES, 3);
    let rhs = MyU32::of(0b0110u32);

    println!("{}", (LHS + rhs).raw());
}
