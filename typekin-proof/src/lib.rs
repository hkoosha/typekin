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
//! use typekin_proof::{IntForm, IntDomain, IntKin, IntPiece};
//!
//! #[derive(Clone, Copy)]
//! struct Port(u16);
//!
//! impl IntKin for Port {
//!     const DOMAIN: IntDomain<Self> = IntDomain::new(false, u16::BITS)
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
//! The promise is a separate, `unsafe` step: `vouched` states that every
//! value safe code can obtain lies in the published domain. Only then may
//! another type skip validation, since an invalid value could cause
//! undefined behavior there. Call `vouched` last: every `with_*` builder
//! withdraws the promise, so the data cannot change after it is made.
//!
//! # Published and accepted values
//!
//! A type whose value field callers can write publishes every raw value,
//! though its constructors accept only its domain. Proofs use the published
//! values. The optional `min`, `max`, and `domain_dsl` describe the accepted
//! ones.
//!
//! # Versioning
//!
//! Typekin re-exports this crate as `typekin::proof`. It has its own
//! version, so different typekin versions can share the same traits. New
//! facts are added as builders and accessors, with defaults for older
//! publishers. Incompatible versions have distinct traits, so a proof cannot
//! silently trust a domain of a different version.

#![no_std]
#![warn(clippy::must_use_candidate)]
#![deny(unsafe_code)]
#![cfg_attr(
    feature = "nightly",
    feature(associated_type_defaults, const_trait_impl, const_convert)
)]

// The domains, one module per kind of type. Read `int` first: its `IntForm` is
// how a set of integers is written, and every integer proof builds on it.
// `vouch` is the promise that any of them can carry.
mod float;
mod int;
#[cfg(feature = "nightly")]
mod nightly;
mod text;
mod vouch;

// The proofs over them: `within` asks whether one integer domain fits into
// another, `implied` adds floats, `rescale` maps one onto another, and
// `closure` asks whether an operator stays inside its domain. `text_within` is
// `within` for text domains. `message`
// words their failures. They are `pub` only because the code typekin
// generates in other crates calls them; nothing handwritten should.

/// Typekin expansions' interface for closure proofs.
#[doc(hidden)]
pub mod closure;

/// Typekin expansions' interface for exact numeric conversion proofs.
#[doc(hidden)]
pub mod implied;

/// The failure messages of proofs, which the macro words the same way.
#[doc(hidden)]
pub mod message;

/// Typekin expansions' interface for integer rescaling.
#[doc(hidden)]
pub mod rescale;

/// Typekin expansions' interface for text domain proofs.
#[doc(hidden)]
pub mod text_within;

/// Typekin expansions' interface for domain proofs.
#[doc(hidden)]
pub mod within;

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
