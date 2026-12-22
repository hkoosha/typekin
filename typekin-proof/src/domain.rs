//! The parts the integer, float, and text domains share.

use core::marker::PhantomData;

// Whether a domain is vouched for: `Some` where it is. Every builder except
// `vouched` sets it to `None`. `fn(T) -> T` makes it invariant in `T`, so
// not even a subtype's promise may stand in for `T`'s: otherwise the domain
// of `Foo<'static>` could pass for that of `Foo<'a>`, promise included.
pub(crate) type Vouch<T> = Option<PhantomData<fn(T) -> T>>;

#[derive(Clone, Copy)]
pub(crate) struct Extremes<T> {
    pub(crate) min: Option<T>,
    pub(crate) max: Option<T>,
    pub(crate) text: Option<&'static str>,
}

impl<T> Extremes<T> {
    pub(crate) const NONE: Self = Self {
        min: None,
        max: None,
        text: None,
    };

    pub(crate) const fn new(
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
