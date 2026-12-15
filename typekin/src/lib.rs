//! Newtypes, capability protocols, and marker hierarchies.
//!
//! The attribute macros come from `typekin-macros`; with the `rt` feature,
// `rt` exists only with the feature, so only then is it a link.
#![cfg_attr(feature = "rt", doc = "[`rt`]")]
#![cfg_attr(not(feature = "rt"), doc = "`rt`")]
//! re-exports `typekin-rt`, the traits that code generated with `rt`
//! implements. [`proof`], `typekin-rt`'s one feature-free module, is always
//! here: generated code names it to tell a type typekin vouches for from
//! one that only looks like it.
//!
//! # Compile time
//!
//! Typekin's macros run on every rebuild of the crate that uses them, and
//! cargo builds proc macros unoptimized in the `dev` profile. Optimizing
//! them makes those rebuilds faster:
//!
//! ```toml
//! [profile.dev.build-override]
//! opt-level = 3
//! ```
//!
//! On 100 validated `u32` wrappers this cut typekin's expansion time by
//! about 40% and `cargo check` by about 10% (4% on 200 bitflags, 16% on 60
//! wrappers with a lens union in the domain); the first build after a clean
//! takes longer, since the proc macro and its dependencies are optimized
//! once.
#![no_std]

pub use typekin_macros::*;
#[cfg(feature = "rt")]
pub use typekin_rt as rt;
pub use typekin_rt::proof;
