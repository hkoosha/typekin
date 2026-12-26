//! Omit `konst` to follow typekin's minimum Rust version. Pin the compiler
//! baseline here so a later minimum does not add new const requirements.
//! Use `konst = none` for a runtime validator. `with = nightly` permits
//! unstable APIs independently of `konst = nightly` (const traits).

#[typekin::integral(
    konst = stable_1_97,
    with = human_readable,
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

fn main() {
    assert_eq!(ROTATED.raw(), 0b11010);
    let rhs = MyU32::of(0b0110u32);

    println!("{}", (LHS + rhs).raw());
}
