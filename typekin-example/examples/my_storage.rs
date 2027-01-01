//! Storage that gives `Option` a niche where the domain leaves one.
//! `storage = niche` stores the value in `NonZero` with an excluded value
//! moved onto 0 (here `!raw`, since `u32::MAX` is excluded): stable, one
//! instruction per read and write. `storage = pattern` (with
//! `with = nightly`) stores a nightly pattern type over the domain's hull:
//! free reads, every value past the hull a niche, but it needs
//! `#![feature(pattern_types)]` here, in the crate that declares the type,
//! and `unsafe = allow`.

#![feature(pattern_types)]

use core::mem::size_of;

#[typekin::integral(
    domain = ..=4_000_000_000,
    storage = niche,
)]
pub struct Reading(u32);

#[typekin::integral(
    domain = ..=4_000_000_000,
    storage = pattern,
    unsafe = allow,
    with = nightly,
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
