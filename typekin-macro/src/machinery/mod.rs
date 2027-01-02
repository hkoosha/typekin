//! What several macros need.

/// The helper type that holds the private functions of a generated type.
pub(crate) mod carrier;

/// The facet module: how generated code uses it, and how it is made.
pub(crate) mod facet;

/// The parts that `overlay = …` and `without = …` turn on and off.
pub(crate) mod flags;

/// The tables of methods that are passed on to the primitive.
pub(crate) mod forward;

/// The settings `friend = …` and `mapped = …`, and the traits behind them.
pub(crate) mod friend;

/// Moves your type into a private module, so that its field can't be reached.
pub(crate) mod hide;

/// Everything else that is shared, such as `const`, checks and error messages.
pub(crate) mod lib;

/// The names of everything that typekin generates.
pub(crate) mod names;

/// Small helpers for text, errors and lists, and for running a macro.
pub(crate) mod runner;

/// The primitives, numbers, operators and methods that the macro knows.
pub(crate) mod values;
