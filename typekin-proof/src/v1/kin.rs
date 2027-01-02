//! The traits through which a type says which values it can hold.

use crate::v1::{
    FloatDomain,
    IntDomain,
    TextDomain,
};

/// An integer type that says which values it can hold.
#[diagnostic::on_unimplemented(
    message = "`{Self}` publishes no integer domain",
    label = "not an integer type of typekin",
    note = "a `friend` publishes its values: declare `{Self}` with `#[typekin::integral]`, or implement `typekin::proof::IntKin` for it",
    note = "for any other type, use `mapped = function({Self})`, which checks every value"
)]
pub trait IntKin: Sized {
    /// The values that `raw()` can return.
    const DOMAIN: IntDomain<Self>;
}

/// A float type that says which values it can hold.
#[diagnostic::on_unimplemented(
    message = "`{Self}` publishes no float domain",
    label = "not a float type of typekin",
    note = "a `friend` publishes its values: declare `{Self}` with `#[typekin::normalized_float]`, or implement `typekin::proof::FloatKin` for it",
    note = "for any other type, use `mapped = function({Self})`, which checks every value"
)]
pub trait FloatKin: Sized {
    /// The values that `raw()` can return.
    const DOMAIN: FloatDomain<Self>;
}

/// A text type that says which texts it can hold.
#[diagnostic::on_unimplemented(
    message = "`{Self}` publishes no text domain",
    label = "not a text type of typekin",
    note = "a `friend` publishes its values: declare `{Self}` with `#[typekin::text]`, or implement `typekin::proof::TextKin` for it",
    note = "for any other type, use `mapped = Make for function({Self})`, which checks every value"
)]
pub trait TextKin: Sized {
    /// The texts that `into_inner()` can return.
    const DOMAIN: TextDomain<Self>;
}
