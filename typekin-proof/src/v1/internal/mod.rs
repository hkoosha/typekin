//! What generated code calls. It is public only because that code is part of
//! other crates, so don't call it by hand.
//!
//! Be careful when you change something here: a project can contain code that
//! an older typekin generated.

/// Whether an operation such as `+` can leave the domain.
pub mod closure;

/// Whether every value of a type fits a float type.
pub mod float_within;

/// The only functions that run in your finished program.
pub mod hot;

/// Error messages.
pub mod message;

/// Where the scale of a `Rescale` friend starts, and how long it is.
pub mod rescale;

/// Whether every text of one type is valid for another.
pub mod text_within;

/// Whether every value of one integer type fits another.
pub mod int_within;
