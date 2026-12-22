# ADR 0018: Numeric construction, raw access and conversions

- Status: Accepted

## Context

A decimal digit declared over `u128` can hold only `0..=9`. Constructing one from `12_u8` can fail, yet every digit fits
in `u8`. Its storage might occupy a single byte. Neither the declared primitive nor the storage alone tells a caller
which conversions are safe.

## Decision

### Crossing into the domain

There are three different questions in the digit example. Is 12 a digit? Which number does a digit denote? Can that
number be represented as a byte? Treating all three as casts would answer the first from the width of the storage,
admitting values that happen to fit but are not digits.

Construction establishes membership in the type's domain. `try_make` preserves a rejected raw input, directly or in a
named error (ADR 0007). Only a type without validation offers unconditional `make`. Parsing and default construction
have the same obligation: the numeric default denotes primitive zero, not an all-zero storage pattern. A derived default
requires known membership; runtime validation of zero is a separate, explicitly panicking choice.

The same issue arises inside a larger expression. Rust gives the result of the first `Add` its own type. That result
could be bound to a variable, passed to another function, or used in the next addition. None of those uses can be
allowed to observe a temporarily invalid value.

Each operation returning a typekin type establishes membership at its own boundary. Mapping makes that boundary explicit
for a whole calculation. If 1 is forbidden, adding 1 and then 2 to a wrapped zero fails at the first operator, but
`try_map(|n| n + 1 + 2)` checks only the final 3. Intermediate primitive values are not values of the type.

### Getting the number back

The digit exposes a `u128` even if the implementation stores a byte. A caller extracting bits or passing the value to a
protocol should not need a different program when a private storage choice changes.

**Observation** through the inherent `raw()` exposes the logical value independently of storage and optional traits.
Single-field types return a copy where the value is `Copy` and borrow otherwise. For numbers this always yields the
declared primitive by value. Unsigned part indices refer to its bits, least significant first, not to memory order.

### Converting to a different primitive

For the conversion to `u8`, what matters is that the **largest possible digit** is 9. Rust's destination-side conversion
traits express the guarantee to generic callers as well as to code with a concrete target: implementing `From` also
supplies `Into` through the standard blanket implementation.

**Conversion out** uses `From<W>` on the destination primitive when exact representation is guaranteed, otherwise
`TryFrom<W>` with rejection rather than truncation. The guarantee depends on the target pointer width and the published
domain, not a private refinement (ADR 0006). If callers can write the field directly or the bounds are unknown, only the
full primitive range justifies an infallible conversion. Conversion *into* another typekin type is a decision of that
target (ADR 0024).

## Rejected alternatives

- **Validation at the end of an operator chain.** An operator cannot tell whether its result is final. A separate
  accumulator would add another type for a boundary already expressible by mapping.
- **Optional, renamed or restricted raw access.** Consumers would need another common way to read a value that
  formatting, conversion and serialization can already reveal.
- **Raw access through `Into` or a shared trait.** Multiple conversion targets make the raw type ambiguous. A conversion
  can consume an owner, and constant trait calls require compiler support that inherent reads do not.
- **Source-side `Into` and `TryInto` alone.** These omit `u8::from(digit)` and `u8::try_from(digit)`. Target-side traits
  also provide the source-side calls through Rust's blanket implementations.
- **Signed fragments and separate high and low halves.** Two's-complement fragments can be mistaken for numeric
  components. Named halves duplicate indexed parts.

## Consequences

The digit can convert infallibly to `u8` even with a wide declared primitive. Widening its published domain can
therefore break callers. Rust also supplies an infallible `TryFrom` for every `From` pair, leaving no room for a
competing fallible conversion while that pair is enabled.
