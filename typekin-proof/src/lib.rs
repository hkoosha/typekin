//! The domains typekin types publish for compile-time proofs.
//!
//! A hand-written type can publish its domain too. This example publishes
//! data without asking other types to trust it:
//!
//! ```
//! use typekin_proof::{Form, IntDomain, IntKin};
//!
//! #[derive(Clone, Copy)]
//! struct Port(u16);
//!
//! impl IntKin for Port {
//!     const DOMAIN: IntDomain<Self> = IntDomain::new(false, u16::BITS)
//!         .with_form(Form::new(1, &[(0, false, 1, false, 1023)]))
//!         .with_extremes(Self(1), Self(1023), "1..=1023");
//! }
//!
//! const LOW: Port = Port::DOMAIN.min().unwrap();
//! assert_eq!(LOW.0, 1);
//! assert!(!Port::DOMAIN.is_vouched());
//! ```
//!
//! The traits are safe to implement. Only the `unsafe` final builder
//! `vouched` promises that every value safe code can obtain lies in the
//! published domain. A proof can then justify skipping validation, even
//! where an invalid value would cause undefined behavior. Every `with_*`
//! builder withdraws that promise. A generated domain describes the API
//! domain, not a narrower `refine`; its optional extremes and text describe
//! the accepted values.
//!
//! # Versioning
//!
//! Typekin re-exports this crate as `typekin::proof`. It is versioned
//! separately so different typekin versions can share the same traits.
//! New facts are added as builders and accessors with defaults for older
//! publishers. Incompatible versions have distinct traits: a proof cannot
//! silently trust a domain of a different version. The hidden engines are
//! the interface for typekin expansions, not for hand-written callers.

#![no_std]
#![deny(unsafe_code)]
#![cfg_attr(
    feature = "nightly",
    feature(associated_type_defaults, const_trait_impl, const_convert)
)]

mod float;
mod int;
#[cfg(feature = "nightly")]
mod nightly;
#[cfg(test)]
mod t_implied;
mod text;

/// Typekin expansions' interface for exact numeric conversion proofs.
#[doc(hidden)]
pub mod implied;

/// Typekin expansions' interface for integer rescaling.
#[doc(hidden)]
pub mod rescale;
/// Typekin expansions' interface for domain proofs.
#[doc(hidden)]
pub mod within;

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

/// An integer wrapper, bitflag value, or packed record.
#[cfg(not(feature = "nightly"))]
pub trait IntKin: Sized {
    /// What the type can hold, as read through `raw()`.
    const DOMAIN: IntDomain<Self>;
}

/// A floating-point wrapper.
pub trait FloatKin: Sized {
    /// What the type can hold, as read through `raw()`.
    const DOMAIN: FloatDomain<Self>;
}

/// A text wrapper.
#[cfg(not(feature = "nightly"))]
pub trait TextKin: Sized {
    /// What the type can hold, as read through `into_inner()`.
    const DOMAIN: TextDomain<Self>;
}

// Invariant in T: not even a subtype's promise may stand in for T's.
// Every builder except `vouched` sets this to None.
type Vouch<T> = Option<core::marker::PhantomData<fn(T) -> T>>;

#[derive(Clone, Copy)]
struct Extremes<T> {
    min: Option<T>,
    max: Option<T>,
    text: Option<&'static str>,
}

impl<T> Extremes<T> {
    const NONE: Self = Self {
        min: None,
        max: None,
        text: None,
    };

    const fn new(
        min: T,
        max: T,
        text: &'static str,
    ) -> Self {
        return Self {
            min: Some(min),
            max: Some(max),
            text: if text.is_empty() { None } else { Some(text) },
        };
    }
}
