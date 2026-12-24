//! The promise that integer, float, and text domains can carry.

use core::marker::PhantomData;

// Makes a type that holds `PhantomData<Invariant<T>>` accept only exactly
// `T`, lifetimes included. With a plain `PhantomData<T>`, Rust would accept
// `Foo<'static>` where `Foo<'a>` is expected. This is only a marker for the
// compiler and no such function ever (need to) exist.
type Invariant<T> = fn(T) -> T;

// Whether the author of `T` promised, through the `unsafe fn vouched`, that
// every `T` holds a value of its domain. `Some` means promised. Changing the
// domain afterwards resets it to `None` as the promise was about the old one.
// It is invariant because a promise about `Foo<'static>` says nothing about
// `Foo<'a>`.
pub(crate) type Vouch<T> = Option<PhantomData<Invariant<T>>>;
