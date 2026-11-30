//! Newtypes, capability protocols, and marker hierarchies.
//!
//! The attribute macros come from `typekin-macros`; with the `rt` feature,
//! [`rt`] re-exports `typekin-rt`, the traits that code generated with `rt`
//! implements.

#![no_std]

pub use typekin_macros::*;
#[cfg(feature = "rt")]
pub use typekin_rt as rt;
