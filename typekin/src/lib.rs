//! Newtypes, capability protocols, and marker hierarchies.
//!
//! Import `typekin::prelude::*` for domain traits and facet methods.
//! The macros come from `typekin-macro`; [`facet`] re-exports `typekin-facet`,
//! the traits generated types implement. [`proof`] publishes the typed domains
//! and compile-time proof engines used by generated code.
//! [`lit!`] makes a value from a constant and checks it at compile time.
//!
//! # Features
//!
//! Cargo unifies features over the dependency graph, so `nightly` counts for
//! every typekin type of the build. It is off by default.
//!
//! - `nightly`: generated code can use what only a nightly compiler has: const
//!   traits (unless `without = konst`), the `step` and `pattern_storage` overlays,
//!   and `math = core`. Each declaring crate needs Rust's feature gates.
//! - `facet_std`, `facet_alloc`, and `facet_serde`: the shared traits' support
//!   for float math, `String` text, and Serde.
//!
//! # Generated `unsafe` code
//!
//! Generated code is safe by default. The overlay `unsafe` on a type
//! (`overlay = unsafe`) lets its code use `unsafe` where that makes it faster
//! or smaller. The environment variable `TYPEKIN_UNSAFE` overrules the
//! overlays of all types in the build: `always_forbidden` or
//! `always_required`. See [`macro@integral`].
//!
//! # Compile time
//!
//! Typekin's macros run on every rebuild of the crate that uses them, and
//! cargo builds proc macros unoptimized in the `dev` profile. Optimizing
//! them MAY make those rebuilds faster:
//!
//! ```toml
//! [profile.dev.build-override]
//! opt-level = 3
//! ```
//!
//! The first build after a clean MAY take longer, since the proc macro and
//! its dependencies are optimized once.
#![no_std]

pub use typekin_facet as facet;
pub use typekin_macro::*;
pub use typekin_proof as proof;
pub use typekin_proof::lit;

/// The domain traits, and the traits with the methods of typekin types.
pub mod prelude {
    pub use typekin_facet::prelude::*;
    pub use typekin_proof::{
        FloatKin,
        IntKin,
        TextKin,
    };
}
