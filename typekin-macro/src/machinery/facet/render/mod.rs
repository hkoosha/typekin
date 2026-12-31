//! Writes the files `typekin-facet/src/zz_gen_*.rs`.

use testable::testable;

/// The traits for bitflags.
mod flags;

/// The module `typekin::facet::num`: traits for primitives.
#[testable]
mod num;

/// The operators and the friend traits.
mod ops;

/// The module `typekin::facet::serde`.
mod serde;

/// The main part, with the trait `Typekin`.
#[testable]
mod traits;

/// The methods of your types.
mod wrap;
