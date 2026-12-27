//! The types that hold one value and check it. There is a folder for each kind.

/// An enum of flags, and the type for a set of them.
pub(crate) mod bitflag;

/// What only float types have. The rest is in `numeric`.
pub(crate) mod float;

/// Integer types, and everything that float types share with them.
pub(crate) mod numeric;

/// Strings that are always valid.
pub(crate) mod text;
