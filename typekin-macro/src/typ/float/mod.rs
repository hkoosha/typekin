//! What only float types have. They share everything else with integers, in
//! `numeric`.

/// The settings that only floats have.
pub(crate) mod cfg;

/// The parts that integers don't have, or that work differently.
pub(crate) mod maker;
