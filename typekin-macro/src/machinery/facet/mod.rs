//! How generated code uses the facet crate, and how that crate is made.

/// What a type needs to use the facet crate.
pub(crate) mod base;

/// Writes the facet crate. Only `just facet-gen` and a test need it.
#[cfg(test)]
#[testable::testable]
mod render;

/// The traits of the facet crate for methods such as `count_ones`.
pub(crate) mod rows;
