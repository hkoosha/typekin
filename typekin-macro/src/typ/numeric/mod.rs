//! Integer types, and everything that float types share with them.

use testable::testable;

/// The body of `try_into_u8` and so on.
#[testable]
mod cast;

/// The settings: everything you write in `#[typekin::integral(...)]`.
pub(crate) mod cfg;

/// The calculation behind an operator or method.
pub(crate) mod compute;

/// The error types of the overlay `error`.
mod error;

/// The parts for `overlay` and `without`, and the names of everything
/// generated.
pub(crate) mod flags;

/// The methods of the primitive, such as `count_ones`.
mod forward;

/// Other types that a type works with, as in `friend = Math for Meters`.
mod friend;

/// Which friends need no check, and the proofs for that.
pub(crate) mod friend_proofs;

/// The trait impls, such as `Debug`, `Hash` and the operators.
mod impls;

/// The methods of typekin itself, such as `raw`, `try_make` and `next`.
pub(crate) mod items;

/// Builds the type: from the struct that you wrote to the finished code.
pub(crate) mod maker;

/// What each overlay means, such as `overlay = sequential`.
pub(crate) mod overlay;

/// `produce = ...`: what an operator returns.
mod produce;

/// Whether the result of an operation needs a check.
#[testable]
mod proof;

/// What a type tells other types about its values.
mod publish;

/// `Rescale` friends: the same place on another scale.
mod rescale;

/// How a type stores its value.
pub(crate) mod storage;

/// The name and the generic parameters of the type.
mod target;
