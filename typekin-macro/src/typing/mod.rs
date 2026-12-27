//! Macros for the type system. Their types don't check a value.

/// `#[typekin::friend]`: a function `of` that accepts several types.
pub(crate) mod friendship;

/// Marker types: empty types that only say something to the compiler.
pub(crate) mod marker_tree;
