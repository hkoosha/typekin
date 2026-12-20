---
type: domain
title: "Wrapper invariants"
description: "Shape, ownership, validation, raw access, Default and Serde."
sources:
  - resource: "typekin family emitters, shared construction machinery and ADRs 0018, 0019, 0031–0033"
---
# Wrapper invariants

## Layout and ownership

- Annotated integral, float, and text tuple structs have exactly one field: a primitive integer, `f32`/`f64`, and an
  unqualified `String`, `Box<str>`, `Arc<str>`, or `&'static str`, respectively. Generic integral and float declarations
  require a private value field and gain private zero-sized marker fields in generated code. Preserve their generic
  identity, bounds, variance, drop checking, and `Send`/`Sync` behavior without imposing extra marker bounds on
  generated `Copy` or `Clone`.
- Every wrapper is `#[repr(transparent)]`, and an item's own `#[repr]` is an error (ADR 0019). Generated wrappers must
  add no runtime state.
- The generated API cannot prevent direct access to a caller-declared public field. Keep validated value fields private
  for an external invariant boundary.
- Every single-field wrapper has `raw()`, always generated and always under that name (ADR 0018): a `Copy` field by
  value (integral and float `const fn raw(self) -> P`, a `&'static str` text's `&'static str`), any other by reference
  (an owned text lends `&str`, `const` where its `as_str` is). Generated code and other typekin types read the value
  through it; there is no key that renames or removes it.
- Prefer consuming transformations over cloning or rollback allocation.
- Avoid hidden allocation, copying, and dynamic dispatch. Text may allocate when its underlying `String` operation
  requires it, and its ingress from a `&str` or a `String` validates before it builds the owner, so a rejected input
  allocates nothing; caller callbacks and Serde backends are outside generated-code allocation guarantees.

## Ingress and transformations

- Generated constructors and transformations must not produce an invalid wrapper through their ordinary safe API.
  Validate ordinary ingress and value-changing results, including friend construction, operators, parsing, and
  deserialization. An unchanged clone of a valid value need not revalidate.
- Integral ANDs its `domain` expression (checked first) with its `valid` callbacks; text treats `valid` callbacks and
  literal `domain` membership as alternatives, and ANDs its declarative constraints (`len`, `chars`, `forbid`/`allow`,
  `case`; ADR 0032) and `parsed = T` (ADR 0033) with the callbacks, in that order; `domain` excludes them all.
- Infallible operators and untrusted friend construction panic on invalid results. Integral `try_make`, `try_map`, and
  `try_of` return the rejected raw value; `try_map` validates only the final mapped value, while `map` panics on
  failure.
- Serde is opt-in with `with = serde`, or on a bitflag root with `serde = auto | name | value`; consuming crates supply
  `serde` directly. Deserialization is an ingress and must revalidate. A bitflag's `auto` uses text for human-readable
  serializers and raw bits otherwise.

## Derived and checked defaults

- A text item's own `#[derive(Default)]` (written below the attribute; bare or `core`/`std::default::Default`) is
  consumed (`zz_lib::take_derive`): a derive inside the private module would build `""` without validation. typekin
  generates `Default` as the owner's empty text without a runtime check, and `pub const EMPTY: Self` where that is a
  constant (`String`, `&'static str`; a `Box<str>` or `Arc<str>` `Default` allocates and is never `const`), decided at
  expansion: allowed without validation or with a `domain` holding `""`, an error at `Default` otherwise, and always an
  error with `valid` callbacks. For those, the opt-in `with = default_or_panic` (instead of the derive) generates a
  `Default` that runs the callbacks on `""` inline and panics on rejection, without `EMPTY`; beside the derive or
  without callbacks it is an error.
- An integral or float item's own `#[derive(Default)]` is consumed the same way (`Cfg::derived_default`, checked in
  `settle_default` once the domain is resolved): typekin generates `Default` from the primitive's default (`0`, `+0.0`)
  without a runtime check and without bounds on generic parameters, allowed when the domain admits zero at every pointer
  width and there are no callbacks, an error at `Default` otherwise. With callbacks, `with = default_or_panic` validates
  zero at runtime and panics; beside the derive, without callbacks, with a domain rejecting zero, or at the `checked`
  overlay it is an error. A bitflag value type takes the flag through its nested `integral = [..]`. Neither family gets
  a zero constant.
- Every generated `Default` (text, integral, float) is a `const impl` by the nightly-only `konst_default` (integral and
  text; text falls back to its `text` master), so `konst = nightly` turns it on and the caller needs `const_default`.
  Its validation is written inline, never through a helper whose constness another flag decides.

See [configuration](../governance/configuration.md) for accepted attributes, [failures](../governance/errors.md) for reporting, [text](text.md) for owner capabilities and [storage](storage.md) for rewritten fields.
