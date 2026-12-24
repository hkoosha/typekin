//! Const-callable extensions selected by the facade's `facet_nightly` feature.
//! An ordinary impl in the same graph publishes data without providing a
//! const constructor. The default argument and proof types are uninhabited.

use core::convert::Infallible;

use crate::{
    IntDomain,
    TextDomain,
};

/// An integer-backed type, bitflag value, or packed record.
pub const trait IntKin: Sized {
    /// What the type can hold, as read through `raw()`.
    const DOMAIN: IntDomain<Self>;

    /// The constructor a nightly packed record can call in constants.
    /// Ordinary implementations use the type's inherent `try_make`.
    #[doc(hidden)]
    type Reader = Self;
    /// The input of the nightly packed-field constructor, when available.
    type Raw: Copy = Infallible;

    /// Validate a decoded field, returning no value on rejection. A type
    /// publishing only its domain accepts no input (`Raw = Infallible`).
    #[must_use]
    fn read(_: Self::Raw) -> Option<Self> {
        return None;
    }
}
/// Adapts a nightly field's const trait method to the inherent `try_make`
/// signature of a stable field. Dispatch is entirely by type projection.
#[doc(hidden)]
pub struct FieldReader<T>(core::marker::PhantomData<T>);

impl<T: IntKin + Copy> FieldReader<T> {
    #[inline(always)]
    pub const fn try_make(value: T::Raw) -> Result<T, T::Raw>
    where
        T: [const] IntKin,
    {
        return match T::read(value) {
            Some(value) => Ok(value),
            None => Err(value),
        };
    }
}

/// A text-backed type.
pub const trait TextKin: Sized {
    /// What the type can hold, as read through `into_inner()`.
    const DOMAIN: TextDomain<Self>;

    /// Evidence that the literal passed this type's validation.
    type Proof = Infallible;

    /// Check a literal. A type with no literal constructor issues no proof.
    #[must_use]
    fn literal(_: &'static str) -> Option<Self::Proof> {
        return None;
    }

    /// Build the owner. Only an owner requiring no allocation can supply
    /// the const conversion; the literal check itself is always const.
    #[must_use]
    fn literal_proven(proof: Self::Proof) -> Self
    where
        Self::Proof: [const] Into<Self>,
    {
        return proof.into();
    }
}
