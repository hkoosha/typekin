//! The `domain` of a number type; that is, which values are valid, and what
//! follows from that.

/// What a domain means for a float type.
pub(crate) mod float;

/// What a domain means for an integer type.
pub(crate) mod int;

/// Whether the result of an integer operation such as `+` is always valid.
pub(crate) mod int_closure;

/// The valid values of an integer type as a list of ranges.
pub(crate) mod int_form;

/// Reads a domain as written, before the type is known.
pub(crate) mod syntax;
