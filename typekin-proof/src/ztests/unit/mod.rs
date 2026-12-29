//! Tests of the proofs and calculations.

/// Whether the result of an operation is always valid, tried on every value.
#[cfg(test)]
mod t_closure;

/// Whether every value of a type fits a float type.
#[cfg(test)]
mod t_float_within;

/// The calculation of `Rescale` friends, with large numbers.
#[cfg(test)]
mod t_hot;

/// Where the scale of a `Rescale` friend starts, and how long it is.
#[cfg(test)]
mod t_rescale;

/// Whether every value of one integer type fits another.
#[cfg(test)]
mod t_within;
