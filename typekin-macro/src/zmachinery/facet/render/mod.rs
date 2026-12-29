//! Writes the files `typekin-facet/src/zz_gen_*.rs`.

use testable::testable;

/// The traits for bitflags.
pub(crate) mod flags;

/// The module `typekin::facet::num`: traits for primitives.
#[testable]
mod num;

/// The operators and the friend traits.
pub(crate) mod ops;

/// The module `typekin::facet::serde`.
pub(crate) mod serde;

/// The main part, with the trait `Typekin`.
#[testable]
mod traits;

/// The methods of your types.
pub(crate) mod wrap;
