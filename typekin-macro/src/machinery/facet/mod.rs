//! How generated code uses the facet module, and how that module is made.

/// What a type needs to use the facet module.
pub(crate) mod base;

/// Writes the facet module. Only `just facet-gen` and a test need it.
#[cfg(test)]
#[testable::testable]
mod render;

/// The traits of the facet module for methods such as `count_ones`.
pub(crate) mod rows;
