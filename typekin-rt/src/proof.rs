//! Who vouches for the domain a typekin integer or text type publishes.
//!
//! Proofs over a type's values (`Within` and `Rescale` friends, the skipped
//! checks of `typekin` friends, packed fields) read what the type publishes
//! through its handle, `<Type>::__TYPEKIN`: `within_raw()`, `within_form()`,
//! `within_no_form()`, and `within_table()` (a text's `text_values()`,
//! `text_length()`, `text_chars()`, and `text_owner()`), and its value
//! through its inherent `raw` (a text's `into_inner`). Anyone can declare a
//! handle with those methods, so they prove nothing alone: a target removes
//! a check on that evidence only where the handle's `voucher()` returns a
//! [`Voucher`] of the very type the target names, which only an `unsafe`
//! call can mint. Any other source is validated, or rejected where the
//! operation cannot fail.
//!
//! This module is the one part of `typekin-rt` that every expansion needs,
//! `with = rt` or not, so it compiles without any feature, and `typekin`
//! always re-exports it as `typekin::proof`. It is an exception to the rule
//! that the runtime is never a required dependency: a target can trust only
//! a token typekin defines, and one shared type lets `rt` and inline types
//! prove each other.

use core::marker::PhantomData;

/// The promise that `T`'s published domain holds every value of `T`.
///
/// A typekin type's handle returns `Some` of it from `voucher()` under
/// `unsafe_code = allow`, and `None` under `deny`. Its field is private, so
/// only [`Voucher::new`], which is `unsafe`, makes one, and a type cannot
/// hand out another type's: a `Voucher<Foo>` is no `Voucher<Bar>`.
pub struct Voucher<T: ?Sized>(PhantomData<fn() -> T>);

impl<T: ?Sized> Voucher<T> {
    /// The promise for `T`.
    ///
    /// # Safety
    ///
    /// `T`'s published domain must hold every value a `T` can hold: every
    /// value of `T` that safe code can obtain lies in the set its handle's
    /// `within_raw()`, `within_form()`, `within_no_form()`, and
    /// `within_table()` describe, as read through its inherent `raw` and
    /// its handle's `within_read`; for a text, every text `into_inner`
    /// returns lies in the set `text_values()`, `text_length()`, and
    /// `text_chars()` describe. Code that holds the voucher may skip
    /// validation and assume the value in `unsafe` code.
    #[inline(always)]
    #[must_use]
    pub const unsafe fn new() -> Self {
        return Self(PhantomData);
    }
}
