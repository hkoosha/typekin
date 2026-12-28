//! The `domain` of a number type; that is, which values are valid, and what
//! follows from that.

/// Whether the result of an operation such as `+` is always valid.
pub(crate) mod closure;

/// What a domain means for a float type.
pub(crate) mod float;

/// What a domain means for an integer type.
pub(crate) mod int;

/// Reads a domain as written, before the type is known.
pub(crate) mod syntax;

/// The valid values of an integer type as a list of ranges.
pub(crate) mod within;
