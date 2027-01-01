# ADR 0019: Standard traits and generated method contracts

- Status: Accepted

## Context

A type can store the complement of an integer to give `Option` a spare bit pattern (ADR 0012). A derived equality test
still works, but a derived ordering reverses the numbers. Conversely, replacing derived equality with an equivalent
hand-written comparison can make a constant of the type unusable as a Rust pattern.

## Decision

### Traits describe the logical value

Typekin types are transparent over their storage, but comparisons, hashing and numeric formatting describe the value,
not its encoding. A shared borrow through `AsRef` is possible only when storage can lend the logical value itself.
Numbers are always `Copy` and `Clone` independently of any markers: a direction tag, for example, distinguishes two
types but is not a value to copy out of a packed record or through a shared reference.

For the complemented representation, reading a number by value allows decoding, while lending `&u32` would expose the
complement. There is no decoded integer in the type for that reference to point at. Equality has a different
requirement: two encodings are equal exactly when their values are. This is enough for a derive, and a derive tells Rust
something an equivalent method body cannot: the compiler can use the constant structurally in a pattern.

Same-type comparisons use Rust's derives when they preserve value semantics and impose no extra bounds. Equality then
supports constant patterns. Ordering additionally depends on the representation preserving order. Comparisons that need
decoding or would otherwise require traits on the markers compare the values directly. A friend comparison does not
duplicate a same-type derive. Float totality and hashing depend on the float domain (ADR 0004).

### When a standard default changes the operation

Equivalent trait methods can also differ in cost. For example, Rust's default floating-point `>=` can take more
instructions than a direct primitive comparison on ARM. In the ARMv7 comparison at optimization level 1, going through
`partial_cmp` took eleven instructions to the primitive's five. An equivalent implementation is preferable to the
default when the latter adds work to the operation (ADR 0040).

A formatting default raises a similar question about meaning rather than cost. Two values displayed as `80` may be a
port and a timeout. That ambiguity is often intentional for presentation, but it defeats the purpose of inspecting the
values in a debugger.

`Debug` distinguishes types with the same value, as in `Port(80)`. `Display` expresses user-facing notation. Text has a
natural spelling and bitflags have a parseable one that preserves unknown bits (ADR 0028). The number `80` alone does
not establish a domain-specific spelling for a port.

### Range iteration means contiguous values

`Step` is an explicit commitment to a linear integer interval, not a consequence of the `nightly` feature or of having a
successor operation. At every pointer width, each unit step between accepted endpoints has to be legal for the primitive
distance to be exact. A hole or an opaque callback prevents that guarantee.

For example, the primitive distance from 1 to 3 is two. If 2 is forbidden, an iterator promising that distance cannot
both take two unit steps and produce only valid members. A counter can simply stop at the hole, but a range claiming to
reach 3 cannot (ADR 0014).

At a boundary, one overflowing step has to agree with repeated unit steps. That is why it stops at the endpoint and
signals overflow rather than wrapping into the interval. Ordinary steps follow the selected arithmetic. Their fixed
result type leaves no error channel, so only infallible steps qualify under `checked` (ADR 0008).

### Diagnostics belong to the call

When a standard method delegates to generated code, the most useful diagnostic still identifies the expression that made
the request. Otherwise two different invalid uses of a port could point to exactly the same line in the declaration.

The location of a failure is part of the caller's experience of an operation. Where Rust can identify the caller, a
panic points to the use of the type, not to an internal forwarding method. A fold invoked by the standard library cannot
identify the original caller that way.

## Rejected alternatives

- **All comparisons through a generic friend bound, or derives on all types.** The former loses structural pattern
  matching even for plain values. The latter can require equality of markers or compare encoded values in the wrong
  order.
- **Explicit relational methods on every target.** This rules out derives even where the defaults match primitive cost.
- **Optional numeric `Copy` and `Clone`.** Shared reads, friend comparisons and copies of packed fields depend on them.
- **Raw-only formatting.** This loses type identity in diagnostics and flag names in display.
- **`Step` implied by the `nightly` feature, or limited to unvalidated types.** The former imposes an unstable trait on
  unrelated declarations. The latter excludes valid intervals. The trait's default panicking steps also fail to express
  wrapping or saturating arithmetic.
- **Per-method attribution.** One forwarding call that loses the caller's location can make a panic point to the
  implementation instead of the failing expression.

## Consequences

Equal values can compare identically under two representations while only one supports constant patterns. A change to a
domain can also remove range iteration: a counter can stop at a hole, but an iterable interval cannot contain one.
