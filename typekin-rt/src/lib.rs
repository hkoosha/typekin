//! The traits typekin's generated code implements under `with = rt` (ADR
//! 0051), reached as `typekin::rt` through `typekin`'s `rt` feature.
//!
//! [`Typekin`] is the base every runtime trait builds on: a raw value, the
//! validation of `try_construct`, and the failure [`Messages`] runtime code
//! panics with. With the `nightly` feature the traits are `const trait`s,
//! which `konst = nightly` implements as `const impl`.
//!
//! [`num`] holds the primitives as traits, for runtime code generic over a
//! wrapper's raw type. [`within`] and [`rescale`] are the `const fn` engines
//! of `Within` and `Rescale` friends.
//!
//! Bring the traits' methods into scope with `use typekin::rt::prelude::*`.

#![no_std]
#![cfg_attr(
    feature = "nightly",
    feature(const_trait_impl, const_destruct, core_float_math)
)]

// `std`'s float methods: the float math of the stable module, and what
// `::core::fNN::math` lacks.
#[cfg(feature = "std")]
extern crate std;

// `String`, for the `String` text traits (`TextString`, `TextEdit`).
#[cfg(feature = "alloc")]
extern crate alloc;

mod zz_gen_engines;
mod zz_gen_messages;
#[cfg(feature = "nightly")]
mod zz_gen_nightly;
#[cfg(feature = "nightly")]
mod zz_gen_num_nightly;
#[cfg(not(feature = "nightly"))]
mod zz_gen_num_stable;
#[cfg(not(feature = "nightly"))]
mod zz_gen_stable;

pub use zz_gen_engines::*;
pub use zz_gen_messages::*;
#[cfg(feature = "nightly")]
pub use zz_gen_nightly::*;
#[cfg(not(feature = "nightly"))]
pub use zz_gen_stable::*;

/// The primitives as traits: the functions typekin forwards, core's checked
/// operators, the constants, and the exact conversions between them.
pub mod num {
    #[cfg(feature = "nightly")]
    pub use crate::zz_gen_num_nightly::*;
    #[cfg(not(feature = "nightly"))]
    pub use crate::zz_gen_num_stable::*;
}

/// Panics with `message` alone, the way all runtime code panics: through
/// `Option::expect`, so the call site passes the message to core's cold
/// `expect_failed` and formats nothing (ADR 0051).
#[inline(always)]
#[track_caller]
#[allow(
    clippy::unnecessary_literal_unwrap,
    reason = "`expect` on `None` is the panic, by design"
)]
pub(crate) const fn fail(message: &'static str) -> ! {
    match Option::<core::convert::Infallible>::None.expect(message) {}
}
