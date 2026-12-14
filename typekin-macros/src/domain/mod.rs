pub(crate) mod closure;
pub(crate) mod float;
pub(crate) mod int;
pub(crate) mod syntax;
pub(crate) mod within;
// Its refutable bindings carry the `@ _` its emitted copies need. Its
// enumeration proofs run only in emitted code and typekin's own tests.
#[allow(clippy::redundant_pattern)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) mod within_const;
