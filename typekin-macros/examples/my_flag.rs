use typekin::prelude::*;

#[typekin::bitflag(
    repr = u128,
    value_name = MyFlags,
    tree = FlagState {
        Enabled,
        Disabled,
    },
    with = [display, human_readable],
)]
pub enum MyFlag {
    Z = 0,
    A = 10,
    B,
    C = 40,
}

const A_BITS: u128 = MyFlag::A.into_value().bits();

fn main() {
    let lhs = MyFlag::A;
    let rhs = MyFlag::B.into_value();

    assert_eq!(lhs.to_string(), "A");
    assert_eq!(A_BITS, 10);
    assert_eq!(lhs.into_value().to_string(), "A");
    assert_eq!(
        "A | 0x1".parse::<MyFlags>().unwrap().bits(),
        MyFlag::B.raw(),
    );
    println!("{:?}", (lhs & rhs) == (rhs & lhs));
    println!("{}", rhs & lhs);
    println!("{}", lhs & rhs);
    println!("{}", lhs);

    for x in MyFlag::iter() {
        println!("{}", x.name());
    }

    let v: MyFlags = MyFlag::C & MyFlag::B;
    println!("auto-conv: {:?}", v);
}
