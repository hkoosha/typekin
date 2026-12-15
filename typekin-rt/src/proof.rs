//! Who vouches for the domain a typekin integer or text type publishes.
//!
//! Proofs over a type's values (`Within` and `Rescale` friends, the skipped
//! checks of `typekin` friends, packed fields) read the type's published
//! domain, its inherent `WITHIN_RAW`, `WITHIN_FORM`, `WITHIN_NO_FORM`, and
//! `WITHIN_TABLE` (or a text's `TEXT_VALUES`, `TEXT_LENGTH`, and
//! `TEXT_CHARS`), and its value through its inherent `raw` (a text's
//! `into_inner`). A target removes a check on that evidence only where an
//! `unsafe impl` of [`Vouched`] stands behind it; any other source is
//! validated, or rejected where the operation cannot fail.
//!
//! This module is the one part of `typekin-rt` that every expansion needs,
//! `with = rt` or not, so it compiles without any feature, and `typekin`
//! always re-exports it as `typekin::proof`. It is an exception to the rule
//! that the runtime is never a required dependency: a target can trust only
//! a trait typekin defines, and one shared trait lets `rt` and inline types
//! prove each other.

use core::marker::PhantomData;

/// A type whose published domain proofs may read. Every typekin integer and
/// text type implements it; [`Trust`] says whether an `unsafe impl` of
/// [`Vouched`] stands behind its published items.
pub trait Published {
    /// [`VouchedBy<Self>`] where `Self: Vouched`, else [`Unvouched`].
    type Trust: Trust<Self>;
}

/// A promise that `Self`'s published domain holds every value `Self`'s
/// readers can return.
///
/// # Safety
///
/// Every value of `Self` that safe code can obtain lies in the set its
/// inherent `WITHIN_RAW`, `WITHIN_FORM`, `WITHIN_NO_FORM`, and
/// `WITHIN_TABLE` describe, as read through its inherent `raw` and
/// `within_read`; for a text, every text `into_inner` returns lies in the
/// set `TEXT_VALUES`, `TEXT_LENGTH`, and `TEXT_CHARS` describe. Code that
/// relies on it may skip validation and assume the value in `unsafe`
/// code. typekin implements it for the types it generates under
/// `unsafe_code = allow`.
pub unsafe trait Vouched: Published {}

/// Whether the published items of `S` are vouched for: the trust of
/// [`Published::Trust`], decided by rustc.
pub trait Trust<S: ?Sized> {
    /// `true` exactly where `S: Vouched`.
    const VOUCHED: bool;
}

/// The trust of a type that does not implement [`Vouched`]: proofs read
/// its published items, but validate its values.
pub enum Unvouched {}

impl<S: ?Sized> Trust<S> for Unvouched {
    const VOUCHED: bool = false;
}

/// The trust of `S: Vouched`. A type can name it only for itself: the
/// trust `Published::Trust` names must be a `Trust<Self>`.
pub struct VouchedBy<S: ?Sized>(PhantomData<S>);

impl<S: ?Sized + Vouched> Trust<S> for VouchedBy<S> {
    const VOUCHED: bool = true;
}

/// Whether `S`'s published items are vouched for.
pub const fn vouched<S: ?Sized + Published>() -> bool {
    return <S::Trust as Trust<S>>::VOUCHED;
}
