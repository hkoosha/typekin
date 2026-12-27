//! Newtypes, capability protocols, and marker hierarchies.
//!
//! Import `typekin::prelude::*` for domain traits and facet methods.
//! The default `facet` feature enables shared traits. For a dependency
//! with `default-features = false`, use `without = external` on each declaration.
//! The macros come from `typekin-macro`; with the `facet` feature,
// `facet` exists only with the feature, so only then is it a link.
#![cfg_attr(feature = "facet", doc = "[`facet`]")]
#![cfg_attr(not(feature = "facet"), doc = "`facet`")]
//! re-exports `typekin-facet`, the traits generated types implement by
//! default. [`proof`] publishes the typed domains and compile-time proof
//! engines used by generated code, even without the facet crate.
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

#[cfg(feature = "facet")]
pub use typekin_facet as facet;
pub use typekin_macro::*;
pub use typekin_proof as proof;

/// Domain traits in every mode and typekin type methods with the facet crate.
pub mod prelude {
    #[cfg(feature = "facet")]
    pub use typekin_facet::prelude::*;
    pub use typekin_proof::{
        FloatKin,
        IntKin,
        TextKin,
    };
}
