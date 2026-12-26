//! What generated code calls: public only because it runs in other crates.
//! Nothing handwritten should use it, but it is not free to change either: a
//! dependency graph can hold code that an older typekin generated.

/// Asks whether an operator stays inside its domain.
pub mod closure;

/// Asks whether an integer or float domain fits into a float one.
pub mod float_within;

/// The only functions that can run in a finished program.
pub mod hot;

/// Error messages.
pub mod message;

/// Finds the range a domain is rescaled from.
pub mod rescale;

/// Asks whether one text domain fits into another.
pub mod text_within;

/// Asks whether one integer domain fits into another.
pub mod int_within;
