//! Which values each typekin type can hold, as constants that the compiler can
//! compare.
//!
//! Everything is in the module [`v1`]. Only the macro [`lit!`] is also here,
//! because Rust puts every exported macro at the root of its crate.
//!
//! # Versioning
//!
//! Typekin re-exports [`v1`] as `typekin::proof`. This crate has a version
//! number of its own, so that types made by different typekin versions can
//! still read each other's domains. New facts come with a default, so older
//! types keep working. Two incompatible versions have different traits, so they
//! never trust each other's domains by mistake.

#![no_std]
#![deny(unsafe_code)]

pub mod v1;
