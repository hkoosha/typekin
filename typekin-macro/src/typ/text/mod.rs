//! `#[typekin::text]`: strings that are always valid.

use testable::testable;

/// The settings.
pub(crate) mod cfg;

/// The rules, such as `len = 1..=8` or `chars = ascii_digit`.
pub(crate) mod constraints;

/// Writes the code of a text type.
pub(crate) mod maker;

/// The methods, such as `as_str`, `len` and `try_push`.
#[testable]
mod methods;

/// The string types that a text type can hold, such as `String`.
pub(crate) mod owner;
