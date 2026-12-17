//! The traits typekin's generated code implements under `with = rt` (ADR
//! 0038), reached as `typekin::rt` through `typekin`'s `rt` feature.
//!
//! [`Typekin`] is the base every runtime trait builds on: a raw value, the
//! validation of `try_construct`, and the failure messages runtime code
//! panics with (`FAILURE_*`). With the `nightly` feature the traits are
//! `const trait`s, which `konst = nightly` implements as `const impl`.
//!
//! The friend protocols and operator dispatch traits (`Seal`, `Make`,
//! `AddRhs`, …) take a token only the expansion can name. An impl generic
//! over the token can still provide a conversion for constructors and
//! default checked methods. It does not grant binary operators on a
//! numeric wrapper: the expansion selects their operands separately.
//!
//! The token decides which types a wrapper's protocol accepts, never
//! whether their published domain may be trusted: a proof over another
//! type's values (`Within`, `Rescale`, `typekin` friends, packed fields)
//! skips a check only where that type's handle hands out a
//! [`proof::Voucher`] of it, which only `unsafe` code can mint; anything
//! else is validated.
//!
//! [`num`] holds the primitives as traits, for runtime code generic over a
//! wrapper's raw type. [`within`] and [`rescale`] are the `const fn` engines
//! of `Within` and `Rescale` friends.
//!
//! Bring the traits' methods into scope with `use typekin::rt::prelude::*`.
//! Named lossless conversions and runtime-backed checked operators use
//! this prelude, including `into_u64` and `checked_add`. Operators, `raw`
//! and stable-const bit-part reads such as `byte0` need no import.
//! [`Typekin::Conversions`] selects the named lossless conversions. Use
//! a [`conversions`] alias or [`Targets`] for a hand-written impl. A
//! standard conversion alone does not add a named method.
//!
//! A runtime wrapper's API is not the inline one under another name. A
//! forward group the runtime provides carries every `checked_*` twin of
//! its rows, where the inline wrapper has one only for a forward that can
//! fail or under `checked_all`.
//!
//! Everything above needs the `traits` feature (on by default, and what
//! `typekin`'s `rt` enables). Without it the crate holds only [`proof`],
//! which every typekin expansion uses, `rt` or not.

#![no_std]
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

pub mod proof;

#[cfg(feature = "traits")]
mod zz_gen_engines;
#[cfg(all(feature = "traits", feature = "nightly"))]
mod zz_gen_nightly;
#[cfg(all(feature = "traits", feature = "nightly"))]
mod zz_gen_num_nightly;
#[cfg(all(feature = "traits", not(feature = "nightly")))]
mod zz_gen_num_stable;
#[cfg(all(feature = "traits", not(feature = "nightly")))]
mod zz_gen_stable;

#[cfg(feature = "traits")]
pub use zz_gen_engines::*;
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

/// Panics with `message` alone, the way all runtime code panics: through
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
