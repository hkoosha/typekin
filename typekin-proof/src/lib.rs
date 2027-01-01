//! Which values each typekin type can hold, as constants that the compiler can
//! compare.
//!
//! # Why it exists
//!
//! In typekin macros, on `friend = Within for Percent`, the macro sees only the name `Percent`, not which values it allows. So every type publishes them in a constant called its *domain*. The generated code then compares the two domains while the compiler runs:
//!
//! 1. `Percent` says what it can hold in `Percent::DOMAIN`, through [`IntKin`],
//!    [`FloatKin`], or [`TextKin`].
//! 2. The other type checks that each of these values is valid for it too.
//! 3. If one is not, the build fails and names it where possible. If all are,
//!    no check is needed in the finished program, as long as `Percent` promises
//!    that its domain is right.
//!
//! # Publishing is not promising
//!
//! Anyone can publish a domain, even a wrong one. This handwritten type
//! publishes its domain, but doesn't promise that it is right:
//!
//! ```
//! use typekin_proof::{IntForm, IntDomain, IntKin, IntPiece};
//!
//! #[derive(Clone, Copy)]
//! struct Port(u16);
//!
//! impl IntKin for Port {
//!     const DOMAIN: IntDomain<Self> = IntDomain::of_unsigned(u16::BITS)
//!         .with_form(IntForm::new(&[IntPiece::new(1, 1023)]))
//!         .with_extremes(Self(1), Self(1023))
//!         .with_domain_dsl("1..=1023");
//! }
//!
//! const LOW: Port = Port::DOMAIN.min().unwrap();
//! assert_eq!(LOW.0, 1);
//! assert!(!Port::DOMAIN.is_vouched());
//! ```
//!
//! The promise is a separate step, the `unsafe` function `vouched`. It says
//! that safe code can never get hold of a value outside the domain. Without it,
//! other types still check the values they get before trusting it. With it, they may skip the
//! check, so a wrong promise can cause **undefined behavior**.
//!
//! Call to `vouched()` must come last, since every `with_*` function takes the promise back, because
//! it was made about the old domain.
//!
//! # Published and accepted values
//!
//! If the value field is public, anyone can store anything in it. Such a type
//! publishes every value of its raw type, although its constructors accept only
//! some of them. Proofs use the published values. `min`, `max` and `domain_dsl`
//! describe the accepted ones.
//!
//! # Versioning
//!
//! Typekin re-exports this crate as `typekin::proof`. It has a version number
//! of its own, so that types made by different typekin versions can still read
//! each other's domains. New facts come with a default, so older types keep
//! working. Two incompatible versions have different traits, so they never
//! trust each other's domains by mistake.

#![no_std]
#![deny(unsafe_code)]

mod float;
mod int;
mod lit;
mod text;

mod kin;
mod vouch;

#[doc(hidden)]
pub mod internal;

#[cfg(test)]
mod ztests;

pub use float::{
    FloatDomain,
    FloatFlags,
    FloatForm,
    FloatInterval,
    FloatKind,
};
pub use int::{
    IntDomain,
    IntForm,
    IntPiece,
    IntValue,
};
pub use kin::{
    FloatKin,
    IntKin,
    TextKin,
};
pub use text::{
    TextDomain,
    TextOwner,
};
