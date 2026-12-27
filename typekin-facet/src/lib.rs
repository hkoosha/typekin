//! The traits typekin's generated code implements under `with = external` (ADR
//! 0038), reached as `typekin::facet` through `typekin`'s `facet` feature.
//!
//! [`Typekin`] is the base every facet trait builds on: a raw value, the
//! validation of `try_construct`, and the failure messages facet code
//! panics with (`FAILURE_*`). With the `nightly` feature the traits are
//! `const trait`s, which `konst = nightly` implements as `const impl`.
//!
//! The friend protocols and operator dispatch traits (`Seal`, `Make`,
//! `AddRhs`, …) take a token only the expansion can name. An impl generic
//! over the token can still provide a conversion for constructors and
//! default checked methods. It does not grant binary operators on a
//! number-backed type: the expansion selects their operands separately.
//!
//! The token decides which types a type's protocol accepts, never
//! whether their published domain may be trusted: a proof over another
//! type's values (friends and packed fields)
//! skips a check only where the source vouches for its published domain.
//!
//! [`num`] holds the primitives as traits, for facet code generic over a
//! type's raw type. [`proof`] holds the shared compile-time engines.
//!
//! Bring the traits' methods into scope with `use typekin::prelude::*`.
//! Named lossless conversions and facet-backed checked operators use
//! this prelude, including `into_u64` and `checked_add`. Operators, `raw`
//! and stable-const bit-part reads such as `byte0` need no import.
//! [`Typekin::Conversions`] selects the named lossless conversions. Use
//! a [`conversions`] alias or [`Targets`] for a hand-written impl. A
//! standard conversion alone does not add a named method.
//!
//! A facet type's API is not the inline one under another name. A
//! forward group the facet crate provides carries every `checked_*` twin of
//! its rows, where the inline type has one only for a forward that can
//! fail or under `checked_all`.
//!
//! Everything above needs the `traits` feature (on by default, and what
//! `typekin`'s `external` enables), except for the [`proof`] re-export.

#![no_std]
// A method of a primitive trait calls the primitive's own method of the same
// name. If it found itself instead, it would never return.
#![deny(unconditional_recursion)]
#![cfg_attr(
    feature = "nightly",
    feature(
        const_trait_impl,
        const_convert,
        const_destruct,
        const_ops,
        const_cmp,
        core_float_math
    )
)]

// `std`'s float methods: the float math of the stable module, and what
// `::core::fNN::math` lacks.
#[cfg(feature = "std")]
extern crate std;

// `String`, for the `String` text traits (`TextString`, `TextEdit`).
#[cfg(feature = "alloc")]
extern crate alloc;

pub use typekin_proof as proof;

#[cfg(all(feature = "traits", feature = "nightly"))]
mod zz_gen_nightly;
#[cfg(all(feature = "traits", feature = "nightly"))]
mod zz_gen_num_nightly;
#[cfg(all(feature = "traits", not(feature = "nightly")))]
mod zz_gen_num_stable;
#[cfg(all(feature = "traits", not(feature = "nightly")))]
mod zz_gen_stable;

#[cfg(all(feature = "traits", feature = "nightly"))]
pub use zz_gen_nightly::*;
#[cfg(all(feature = "traits", not(feature = "nightly")))]
pub use zz_gen_stable::*;

/// The primitives as traits: the functions typekin forwards, core's checked
/// operators, the constants, and the exact conversions between them.
#[cfg(feature = "traits")]
pub mod num {
    #[cfg(feature = "nightly")]
    pub use crate::zz_gen_num_nightly::*;
    #[cfg(not(feature = "nightly"))]
    pub use crate::zz_gen_num_stable::*;
}

/// Panics with `message` alone, the way all facet code panics: through
/// `Option::expect`, so the call site passes the message to core's cold
/// `expect_failed` and formats nothing (ADR 0038).
#[cfg(feature = "traits")]
#[inline(always)]
#[track_caller]
#[allow(
    clippy::unnecessary_literal_unwrap,
    reason = "`expect` on `None` is the panic, by design"
)]
pub(crate) const fn fail(message: &'static str) -> ! {
    match Option::<core::convert::Infallible>::None.expect(message) {}
}
