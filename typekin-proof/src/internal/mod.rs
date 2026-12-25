//! What generated code calls: public only because it runs in other crates.
//! Nothing handwritten should use it, but it is not free to change either: a
//! dependency graph can hold code that an older typekin generated.

/// Asks whether an operator stays inside its domain.
pub mod closure;

pub mod implied;

/// Error messages.
pub mod message;

/// Maps one domain onto another.
pub mod rescale;

/// Asks whether one text domain fits into another.
pub mod text_within;

/// Asks whether one integer domain fits into another.
pub mod int_within;

#[cfg(feature = "nightly")]
pub use field_reader::FieldReader;

#[cfg(feature = "nightly")]
mod field_reader;
