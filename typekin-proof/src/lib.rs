//! The values each typekin type can hold, as constants the compiler can
//! check.
//!
//! # Why it exists
//!
//! A macro sees tokens, not types. In `friend = _(Src) -> Within`, it sees
//! only the path `Src`, not which values `Src` allows. So each type
//! publishes them as a constant, its *domain*, and the generated code
//! compares the two domains while the compiler evaluates constants:
//!
//! 1. `Src` publishes `Src::DOMAIN`, through [`IntKin`], [`FloatKin`], or
//!    [`TextKin`]. Think of it as the type's public data sheet.
//! 2. The code generated for the target checks that every value in it is
//!    valid for the target too.
//! 3. If one is not, the build fails, with that value where it is known. If
//!    all are, and `Src` promises that its domain is right (see below), the
//!    conversion needs no check at run time.
//!
//! # Publishing is not promising
//!
//! Anyone can publish a domain, even a wrong one, so the traits are safe to
//! implement. This handwritten type publishes its domain without asking
//! other types to trust it:
//!
//! ```
//! use typekin_proof::{Form, IntDomain, IntKin, Piece, Value};
//!
//! #[derive(Clone, Copy)]
//! struct Port(u16);
//!
//! impl IntKin for Port {
//!     const DOMAIN: IntDomain<Self> = IntDomain::new(false, u16::BITS)
//!         .with_form(Form::new(1, &[Piece {
//!             residue: 0,
//!             lo: Value::non_negative(1),
//!             hi: Value::non_negative(1023),
//!         }]))
//!         .with_extremes(Self(1), Self(1023), "1..=1023");
//! }
//!
//! const LOW: Port = Port::DOMAIN.min().unwrap();
//! assert_eq!(LOW.0, 1);
//! assert!(!Port::DOMAIN.is_vouched());
//! ```
//!
//! The promise is a separate, `unsafe` step: `vouched` states that every
//! value safe code can obtain lies in the published domain. Only then may
//! another type skip validation, since an invalid value could cause
//! undefined behavior there. Call `vouched` last: every `with_*` builder
//! withdraws the promise, so the data cannot change after it is made.
//!
//! # Published and accepted values
//!
//! With `refine`, a type can accept less than it publishes: it publishes
//! `0..=100`, say, but accepts only `0..=63`. Proofs use the published
//! values, so no other type comes to depend on the private restriction. The
//! optional `min`, `max`, and `text` describe the accepted values.
//!
//! # Versioning
//!
//! Typekin re-exports this crate as `typekin::proof`. It has its own
//! version, so different typekin versions can share the same traits. New
//! facts are added as builders and accessors, with defaults for older
//! publishers. Incompatible versions have distinct traits, so a proof cannot
//! silently trust a domain of a different version.

#![no_std]
#![deny(unsafe_code)]
#![cfg_attr(
    feature = "nightly",
    feature(associated_type_defaults, const_trait_impl, const_convert)
)]

// The domains, one module per kind of type. Read `int` first: its `Form` is
// how a set of integers is written, and every integer proof builds on it.
mod domain;
mod float;
mod int;
#[cfg(feature = "nightly")]
mod nightly;
mod text;

// The proofs over them: `within` for integers, then `implied`, which adds
// floats, and `rescale`. They are `pub` only because the code typekin
// generates in other crates calls them; nothing handwritten should.

/// Typekin expansions' interface for exact numeric conversion proofs.
#[doc(hidden)]
pub mod implied;

/// Typekin expansions' interface for integer rescaling.
#[doc(hidden)]
pub mod rescale;
/// Typekin expansions' interface for domain proofs.
#[doc(hidden)]
pub mod within;

#[cfg(test)]
mod ztests;

pub use float::{
    FloatDomain,
    FloatForm,
    FloatInterval,
    FloatKind,
};
pub use int::{
    Form,
    IntDomain,
};
#[cfg(feature = "nightly")]
pub use nightly::{
    FieldReader,
    IntKin,
    TextKin,
};
pub use text::{
    TextDomain,
    TextOwner,
};
pub use within::{
    Piece,
    Value,
};

/// An integer-backed type, bitflag value, or packed record.
#[cfg(not(feature = "nightly"))]
pub trait IntKin: Sized {
    /// What the type can hold, as read through `raw()`.
    const DOMAIN: IntDomain<Self>;
}

/// A float-backed type.
pub trait FloatKin: Sized {
    /// What the type can hold, as read through `raw()`.
    const DOMAIN: FloatDomain<Self>;
}

/// A text-backed type.
#[cfg(not(feature = "nightly"))]
pub trait TextKin: Sized {
    /// What the type can hold, as read through `into_inner()`.
    const DOMAIN: TextDomain<Self>;
}
