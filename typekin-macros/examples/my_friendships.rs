use std::ops::BitXor;

#[derive(Debug, Clone, Copy)]
struct Thing0(u128);

// A source converts one way: declared again, it names the same conversion.
fn convert(it: Thing0) -> u128 {
    return it.0.bitxor(0b01);
}

#[typekin::friends(
    with = human_readable,
    relation = u128,
    friend = [
        convert(Thing0) -> [Make],
        convert(Thing0) -> [Bit],
    ],
    scope = things,
)]
#[derive(Debug, Clone, Copy)]
pub struct Thingy(u128);

impl Thingy {
    fn of_parts(it: u128) -> Self {
        return Self(it);
    }
}

fn requires_bit<T: things::Bit>(it: T) -> u128 {
    return it.to_u128();
}

fn main() {
    let vv = Thing0(7);
    let it = Thingy::of(vv);
    assert_eq!(it.0, vv.0.bitxor(0b01));

    let vv = Thing0(0b01101);
    let bit = requires_bit(vv);
    assert_eq!(bit, 0b01100);
}
