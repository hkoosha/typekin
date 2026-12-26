//! The traits that publish a type's domain.

use crate::{
    FloatDomain,
    IntDomain,
    TextDomain,
};

/// An integer-backed type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` publishes no integer domain",
    label = "not an integer type of typekin",
    note = "a `friend` publishes its values: declare `{Self}` with `#[typekin::integral]`, or implement `typekin::proof::IntKin` for it",
    note = "for any other type, use `mapped = function({Self})`, which checks every value"
)]
pub trait IntKin: Sized {
    /// What the type can hold, as read through `raw()`.
    const DOMAIN: IntDomain<Self>;
}

/// A float-backed type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` publishes no float domain",
    label = "not a float type of typekin",
    note = "a `friend` publishes its values: declare `{Self}` with `#[typekin::float]`, or implement `typekin::proof::FloatKin` for it",
    note = "for any other type, use `mapped = function({Self})`, which checks every value"
)]
pub trait FloatKin: Sized {
    /// What the type can hold, as read through `raw()`.
    const DOMAIN: FloatDomain<Self>;
}

/// A text-backed type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` publishes no text domain",
    label = "not a text type of typekin",
    note = "a `friend` publishes its values: declare `{Self}` with `#[typekin::text]`, or implement `typekin::proof::TextKin` for it",
    note = "for any other type, use `mapped = Make for function({Self})`, which checks every value"
)]
pub trait TextKin: Sized {
    /// What the type can hold, as taken out by `into_inner()`.
    const DOMAIN: TextDomain<Self>;
}
