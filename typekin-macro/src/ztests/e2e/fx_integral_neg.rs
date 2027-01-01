use crate::*;

#[typekin::integral(konst = false)]
pub struct Signed(i32);

#[typekin::integral(konst = false, overlay = sequential)]
pub struct Checked(i32);

#[typekin::integral(konst = false, overlay = circular)]
pub struct Turn(i8);

#[typekin::integral(konst = false, domain = 0..=10)]
pub struct NonNegative(i32);

#[typekin::integral(konst = false, domain = -10..=10)]
pub struct Symmetric(i32);

#[typekin::integral(konst = false, domain = !{0})]
pub struct NotZero(i32);

#[typekin::integral(konst = false, domain = -10..=5)]
pub struct Lopsided(i32);

#[typekin::integral(konst = false)]
pub struct Wide(u64);

#[typekin::integral(konst = false)]
pub struct Huge(u128);

#[typekin::integral(konst = false)]
pub struct Count(u32);

#[typekin::integral(konst = false)]
pub struct Offset(i64);

#[typekin::integral(konst = false)]
pub struct Index(usize);
