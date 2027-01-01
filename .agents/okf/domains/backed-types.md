---
type: domain
title: "Typekin type invariants"
description: "Shape, ownership, validation, raw access, Default and Serde."
sources:
  - resource: "typekin family emitters, shared construction machinery and ADRs 0015, 0018, 0019, 0031–0033 and 0037"
---
# Typekin type invariants

## Layout and ownership

- Annotated integral, float, and text tuple structs have exactly one field: a primitive integer, `f32`/`f64`, and an
  unqualified `String`, `Box<str>`, `Arc<str>`, or `&'static str`, respectively. Generic integral and float declarations
  require a private value field. Append private zero-sized markers in parameter order (ADR 0015): an invariant
  `PhantomData` for a type (`NumericTarget::invariant_marker`), `PhantomData<&'a ()>` for a lifetime, and a marker
  carrying the const argument for a const parameter. A type marker must stay invariant: the domain can depend on the
  parameter, so a coercion would carry a value past its validation. Preserve generic identity, bounds, drop checking and
  `Send`/`Sync` without imposing extra marker bounds on generated `Copy`, `Clone` or
  [comparisons](friends.md#relations-derives-and-copy).
- Every type is `#[repr(transparent)]`, and an item's own `#[repr]` is an error (ADR 0019). Generated types must
  add no runtime state.
- The generated API cannot prevent direct access to a caller-declared public field. Keep validated value fields private
  for an external invariant boundary.
- Every single-field type has `raw()`, always generated and always under that name (ADR 0018): a `Copy` field by
  value (integral and float `const fn raw(self) -> P`, a `&'static str` text's `&'static str`), any other by reference
  (an owned text lends `&str`, `const` where its `as_str` is). Generated code and other typekin types read the value
  through it; there is no key that renames or removes it.
- Keep the type name and the logical value in numeric `Debug` (`Port(80)`), and use the raw value for numeric
  formatting, never the encoding or markers. Text `Display` shows the contents; [bitflag display](bitflag.md)
  follows the flag grammar.
- Prefer consuming transformations over cloning or rollback allocation.
- Avoid hidden allocation, copying, and dynamic dispatch. Text may allocate when its underlying `String` operation
  requires it, and its ingress from a `&str` or a `String` validates before it builds the owner, so a rejected input
  allocates nothing; caller callbacks and Serde backends are outside generated-code allocation guarantees.

## Ingress and transformations

- Generated constructors and transformations must not produce an invalid value through their ordinary safe API.
  Validate ordinary ingress and value-changing results, including friend construction, operators, parsing, and
  deserialization. An unchanged clone of a valid value need not revalidate.
- Integral ANDs the set of its `domain` (checked first) with the functions beside it; the `domain` of a text is either
  literals or functions, and text ANDs its declarative constraints (`len`, `chars`, `forbid`/`allow`,
  `case`; ADR 0032) and `parsed = T` (ADR 0033) with the functions, in that order; literals exclude them all.
- Infallible operators and untrusted friend construction panic on invalid results. Integral `try_make`, `try_map`, and
  `try_of` return the rejected raw value, except that `try_of` returns an `Option` of it for a
  [friend whose value may not fit](friends.md#construction-and-capabilities); `try_map` validates only the final mapped
  value, while `map` panics on failure.
- Select Serde on the declaration (`overlay = serde`), not by enabling a dependency feature. For conditional support,
  use `cfg_attr` to select the appropriate typekin attribute on the declaration. The consumer needs a direct `serde`
  dependency; its `derive` feature is unnecessary. For shared helpers see [facet features](facets.md#family-specific-traits).
  Deserialization is an ingress and must revalidate.
- On a bitflag root, `serde = auto | name | value` covers both the enum and the set. `auto` uses names in
  human-readable formats and bits otherwise. Reject a nested `integral = [overlay = serde]` beside a root mode;
  on its own the nested request covers only the value type. A nested `without = serde` wins over the root mode.

## Derived and checked defaults

- Consume a text item's `#[derive(Default)]` below the attribute (`machinery::lib::take_derive`; bare or qualified
  through `core` or `std`). An ordinary derive inside the private module would bypass validation. Generate the owner's
  empty text without a runtime check only when the declaration admits `""`: no validation, a literal domain containing
  it, or declarative constraints whose `len` admits zero. Only `String` and `&'static str` also get `pub const EMPTY:
  Self`.
- Reject the derive with callbacks or `parsed`. For these checks, `overlay = default_or_panic` is available instead if
  `len` admits zero. Run the parser and callbacks as applicable on `""` before building the owner; rejection panics.
  There is no `EMPTY`. Reject it beside the derive, without either opaque check or if `len` excludes zero.
- An integral or float item's own `#[derive(Default)]` is consumed the same way (`Cfg::derived_default`, checked in
  `settle_default` once the domain is resolved): typekin generates `Default` from the primitive's default (`0`, `+0.0`)
  without a runtime check and without bounds on generic parameters, allowed when the domain admits zero at every pointer
  width and there are no callbacks, an error at `Default` otherwise. With callbacks, `overlay = default_or_panic` validates
  zero at runtime and panics; beside the derive, without callbacks, with a domain rejecting zero, or at the `checked`
  overlay it is an error. A bitflag value type takes the feature through its nested `integral = [..]`. Neither family gets
  a zero constant.
- With the `nightly` feature, `konst = true` gives a `const` implementation of `Default` for numbers, `String` and `&'static str`; the
  declaring crate needs `const_default`. Keep validation inline and subject to Rust's const-call requirements.
  `Box<str>` and `Arc<str>` defaults are never `const`.

See [configuration](../governance/configuration.md) for accepted attributes, [failures](../governance/errors.md) for reporting, [text](text.md) for owner capabilities and [storage](storage.md) for rewritten fields.
