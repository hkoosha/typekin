//! The traits that publish a type's domain.

use crate::{
    FloatDomain,
    IntDomain,
    TextDomain,
};

/// An integer-backed type.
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
pub trait TextKin: Sized {
    /// What the type can hold, as taken out by `into_inner()`.
    const DOMAIN: TextDomain<Self>;
}
