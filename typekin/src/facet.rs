//! The traits typekin's generated code implements (ADR 0038).
//!
//! [`Typekin`] is the base every facet trait builds on: a raw value, the
//! validation of `try_construct`, and the failure messages facet code
//! panics with (`FAILURE_*`). With the `nightly` feature the traits are
//! `const trait`s, which generated types implement as `const impl`.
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
//! type's raw type.
//!
//! Bring the traits' methods into scope with `use typekin::prelude::*`.
//! Named lossless conversions and facet-backed checked operators use
//! this prelude, including `into_u64` and `checked_add`. Operators, `raw`
//! and stable-const bit-part reads such as `byte0` need no import.
//! [`Typekin::Conversions`] selects the named lossless conversions. Use
//! a [`conversions`] alias or [`Targets`] for a hand-written impl. A
//! standard conversion alone does not add a named method.

#[cfg(feature = "nightly")]
pub use crate::gen_nightly::*;
#[cfg(not(feature = "nightly"))]
pub use crate::gen_stable::*;

/// The primitives as traits: the functions typekin forwards, core's checked
/// operators, the constants, and the exact conversions between them.
pub mod num {
    #[cfg(feature = "nightly")]
    pub use crate::gen_num_nightly::*;
    #[cfg(not(feature = "nightly"))]
    pub use crate::gen_num_stable::*;
}

/// Panics with `message` alone, the way all facet code panics: through
/// `Option::expect`, so the call site passes the message to core's cold
/// `expect_failed` and formats nothing (ADR 0038).
#[inline(always)]
#[track_caller]
#[allow(
    clippy::unnecessary_literal_unwrap,
    reason = "`expect` on `None` is the panic, by design"
)]
pub(crate) const fn fail(message: &'static str) -> ! {
    match Option::<core::convert::Infallible>::None.expect(message) {}
}
