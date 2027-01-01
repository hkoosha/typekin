//! Storage that gives `Option` a niche where the domain leaves one.
//! `overlay = niche_storage` stores the value in `NonZero` with an excluded
//! value moved onto 0 (here `!raw`, since `u32::MAX` is excluded): stable, one
//! instruction per read and write. `overlay = pattern_storage` stores a
//! nightly pattern type over the domain's hull: free reads, every value past
//! the hull a niche, but it needs the `unsafe` overlay, typekin's `nightly`
//! feature, and `#![feature(pattern_types)]` here, in the crate that declares
//! the type. `without = konst` avoids the other Rust features that const traits
//! need.

#![feature(pattern_types)]

use core::mem::size_of;

#[typekin::integral(
    without = konst,
    domain = ..=4_000_000_000,
    overlay = niche_storage,
)]
pub struct Reading(u32);

#[typekin::integral(
    without = konst,
    domain = ..=4_000_000_000,
    overlay = [pattern_storage, unsafe],
)]
pub struct Sample(u32);

fn main() {
    let reading = Reading::try_make(7).unwrap();
    let sample = Sample::try_make(7).unwrap();

    // `raw()` decodes: the stored bits are `!7`, which only `transmute`
    // or FFI would see.
    println!("{} {}", reading.raw(), sample.raw());

    // 4 bytes each; a plain `u32`-backed type takes 8 in an `Option`.
    println!("{}", size_of::<Option<Reading>>());
    // Pattern storage has a niche per excluded value: still 4 bytes.
    println!("{}", size_of::<Option<Option<Sample>>>());
}
