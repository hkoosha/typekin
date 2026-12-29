//! `#[typekin::bitflag]`: an enum of flags, and the type for a set of them.

use testable::testable;

/// The settings.
pub(crate) mod cfg;

/// Writes the code of a bitflag.
pub(crate) mod maker;

/// The methods, such as `contains_all`, `insert` and `iter`.
#[testable]
mod methods;
