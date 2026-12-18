//! Newtypes, capability protocols, and marker hierarchies.
//!
//! Import `typekin::prelude::*` for domain traits and runtime methods.
//! The default `rt` feature enables the shared runtime. For a dependency
//! with `default-features = false`, use `without = rt` on each declaration.
//! The macros come from `typekin-macros`; with the `rt` feature,
// `rt` exists only with the feature, so only then is it a link.
#![cfg_attr(feature = "rt", doc = "[`rt`]")]
#![cfg_attr(not(feature = "rt"), doc = "`rt`")]
//! re-exports `typekin-rt`, the traits that code generated with `rt`
//! implements. [`proof`] publishes the typed domains and compile-time proof
//! engines used by generated code, even without the runtime.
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
pub use typekin_proof as proof;
#[cfg(feature = "rt")]
pub use typekin_rt as rt;

/// Domain traits in every mode and wrapper methods with the runtime.
pub mod prelude {
    pub use typekin_proof::{
        FloatKin,
        IntKin,
        TextKin,
    };
    #[cfg(feature = "rt")]
    pub use typekin_rt::prelude::*;
}
