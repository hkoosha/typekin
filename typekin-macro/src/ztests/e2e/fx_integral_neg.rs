use crate::*;

#[typekin::integral(without = konst)]
pub struct Signed(i32);

#[typekin::integral(without = konst, overlay = sequential)]
pub struct Checked(i32);

#[typekin::integral(without = konst, overlay = circular)]
pub struct Turn(i8);

#[typekin::integral(without = konst, domain = 0..=10)]
pub struct NonNegative(i32);

#[typekin::integral(without = konst, domain = -10..=10)]
pub struct Symmetric(i32);

#[typekin::integral(without = konst, domain = !{0})]
pub struct NotZero(i32);

#[typekin::integral(without = konst, domain = -10..=5)]
pub struct Lopsided(i32);

#[typekin::integral(without = konst)]
pub struct Wide(u64);

#[typekin::integral(without = konst)]
pub struct Huge(u128);

#[typekin::integral(without = konst)]
pub struct Count(u32);

#[typekin::integral(without = konst)]
pub struct Offset(i64);

#[typekin::integral(without = konst)]
pub struct Index(usize);
