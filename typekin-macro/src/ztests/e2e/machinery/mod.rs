//! Helpers for the `e2e` tests.

/// Checks that something does not exist, such as a method or an impl.
pub mod absent;

/// Counts allocations.
pub mod alloc;

/// Builds the code whose assembly is compared, and reads it.
pub mod asm;

/// Checks for panics, traits and assembly.
pub mod asserts;

/// Other crates that use typekin, to test what compiles and what doesn't.
pub mod fixture;

/// Which functions are compared in the assembly tests.
pub mod ops;

/// Runs other programs, such as `cargo`.
pub mod proc;

/// Checks text in constants.
pub mod text;
