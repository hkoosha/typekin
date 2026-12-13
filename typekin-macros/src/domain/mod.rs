pub(crate) mod closure;
pub(crate) mod float;
pub(crate) mod int;
pub(crate) mod syntax;
pub(crate) mod within;
// Its refutable bindings carry the `@ _` its emitted copies need.
#[allow(clippy::redundant_pattern)]
pub(crate) mod within_const;
