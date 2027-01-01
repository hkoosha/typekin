# Typekin Philosophy

This document records the design principles behind Typekin. It explains which features belong in the crate, what its
APIs promise, and why some plausible features are intentionally absent.

## Mission

Typekin defines transparent newtypes and explicit relationships between them. Its purpose is not merely to reduce
newtype boilerplate. Its distinguishing purpose is to control:

- which owned values may construct a type;
- which operations are available between related types;
- where validation occurs;
- whether a conversion is an infallible contract or an expected fallible operation;
- how values move through a graph of validated types.

Once a value enters the validated graph through an ordinary safe path, generated construction and transformation APIs
must preserve its invariant.

Features are appropriate when they strengthen this model or make it practical to use. Broad support for unrelated inner
types, sanitization, regexes, or arbitrary derives is not automatically aligned with the mission. A type that only needs
construction-time validation may be better served by a general newtype crate.

## Friendship Is an Infallible Contract

Friendship declares permission and an infallible construction capability. It is not an alternative spelling of Rust's
standard conversion traits and is not Typekin's fallible conversion framework.

### Friendship Converts Indirectly Through a Relation

`From<Source> for Target` describes one direct conversion:

```text
Source -> Target
```

The implementation knows both endpoints and owns the entire conversion. Rust then supplies `Into<Target> for Source`.
There may be separate `From` implementations for different source types, but every implementation is still a direct
source-to-target edge.

Friendship separates conversion from target construction:

```text
Source -> Target's relation -> Target
```

For example, a target whose relation is `u32` defines how a `u32` becomes the target. Each friend separately defines how
it becomes that target's `u32` relation. The target does not need a direct `From<FriendA>` or `From<FriendB>`
implementation, and neither friend needs a direct `Into<Target>` implementation.

This separation is useful even though Rust permits both `From<FriendA> for Target` and `From<FriendB> for Target`.
Friendship centralizes the relation-to-target step and keeps each friend's responsibility limited to producing the
shared relation. Construction, validation, and generated operations can then reuse that relation without repeating
direct conversions for every source-target pair.

The protocol is scoped to the target rather than globally to the relation. The same source type can therefore convert to
`u32` differently for two targets:

```text
Source -> TargetA's u32 relation -> TargetA
Source -> TargetB's u32 relation -> TargetB
```

Those two source-to-`u32` conversions may use different functions. A global `Into<u32> for Source` cannot express that
distinction because Rust permits only one implementation for the `Source` and `u32` pair. Friendship needs no global
`Into<u32>`, `Into<TargetA>`, or `Into<TargetB>` implementation. The target-specific protocol supplies the context that
standard conversion traits do not carry.

Friendship also governs more than construction. Capabilities such as `Make`, `Math`, `Bit`, and `Rel` state how a friend
may participate. A conversion may also be specific to one capability, representing the same source differently for
different operations. `From` grants only a direct construction conversion and does not model these permissions.

### Friendship Compared With `From` and `TryFrom`

`From` and friendship are both infallible at the type-signature level, but their models differ:

- `From` is a direct, globally coherent source-to-target conversion.
- Friendship is a target-scoped, capability-gated conversion through a shared relation.
- `From` requires a direct implementation for each source-target pair.
- Friendship lets the target own relation-to-target construction while each friend only supplies its target-specific
  relation.

`TryFrom` is also a direct source-to-target conversion, but rejection is an ordinary result represented by its
associated `Error` type. It is the correct choice when callers are expected to handle invalid input.

Friendship has no fallible result. A friend conversion consumes its source. Construction through a friend validates the
converted relation. If validation rejects it, the operation panics because the declared infallible contract was
violated. A friend marked `typekin` is a typekin type with a published domain: construction skips only the checks that
domain already implies and validates the rest. Nothing is trusted on the friend author's word; the domain is trusted
because typekin generated it, and only user `unsafe` code can break it.

Expected rejection therefore does not belong in friendship. The caller should implement `TryFrom` and use `TryInto`.
`try_of` exists at both `panic_at` levels and reports what `try_make` reports. For a friend whose value may not fit the
raw type, it also tells a value that does not fit from one that is invalid. A friendship panic signals a broken
programming contract, not a routine parse or validation outcome.

## Validation Belongs on Every Generated Ingress

Validation is not limited to a named constructor. Every generated safe path that can create a typekin value must either:

- run all configured validators;
- be statically incapable of creating an invalid value; or
- skip exactly the checks a published typekin domain already implies.

This includes arithmetic and bitwise results, text mutation, standard conversions, parsing, and deserialization.

Validation after every integral operator is deliberate. It ensures every intermediate value is valid, but it also
means an expression can panic on an invalid intermediate result even when its mathematical final result would have been
valid.

For intentional final-state-only validation, integer-backed types provide a separate mapping operation. Its fallible
form returns the rejected final raw value; its infallible form panics. This does not weaken ordinary operator semantics.

Validation moves to compile time when the compiler can carry it, never by weakening it:

- A literal macro (`port!(443)`) evaluates the ordinary validating constructor in a `const`, so an invalid constant is a
  compile error rather than a runtime panic.
- An operation whose results the domain provably contains (`Percent / Percent` on `..=100`) is statically incapable of
  creating an invalid value. It skips the runtime check, says so in its documentation, and `prove` turns the proof into
  a checked requirement. A proof is a sound over-approximation; an operation that cannot be proven keeps its check.
- A `Within` friendship edge (`friend = Within for Percent` on a `..=255` byte) is the same idea across types: rustc
  proves at compile time that every value the source can hold lies in the target's domain, and a failed proof is a
  compile error with a counterexample. It is statically incapable of creating an invalid value, not a bypass: nothing is
  trusted, and the debug check stays.

## Wrapped Values Behave Like Their Raw Values by Default

By default, a typekin type behaves on the surface the way its raw value behaves in the language. `a + b` on two values
of the type returns another, just as `a + b` on two `u32` values returns a `u32`. A zero divisor panics, as it does in
Rust, and overflow follows the build's overflow checks. Typekin adds its own validation on top of that, but it does not
change the shape of everyday operations.

A library whose `a + b` returns a `Result` by default is too painful to use. Stricter behavior is a per-type opt-in,
never the default: typekin's own checks in every build, or operators that return a `Result` and never panic.

## Panic and Fallibility Are Different Contracts

Generated operator traits and explicitly infallible friendship operations may panic when their result violates the
target invariant. Trait signatures leave no place for a validation error, and invalid output represents a contract
failure.

APIs designed for expected rejection return `Result` or `Option`. The choice is made at the API boundary rather than
hidden behind a global mode.

Typekin does not attempt to make every operation fallible. Parallel fallible and infallible APIs are added only when
they express materially different invariant semantics, such as final-state integral mapping.

## Ownership Is Part of the Capability Model

Friend conversions consume their source. Typekin does not automatically forward friendship through references, clone
values behind the caller's back, or retain a rollback copy.

Text mutation also consumes the value. Mutation occurs in the owned `String`, then the final value is validated. No
mutable reference to the backing `String` may escape while it is wrapped.

Returning an invalid mutated `String` could be implemented without another heap allocation by moving its existing
buffer. It is intentionally not part of the current API because an error carrying a `String` is ambiguous: callers may
reasonably expect either the original valid text or the mutated invalid candidate. Recovering the original after
arbitrary mutation generally requires cloning, allocation, or an operation-specific rollback log.

The current text mutation API therefore returns `Err(())` and consumes rejected state. If recovery is added in the
future, it should use an explicitly named API and a concrete rejected-value type that makes the semantics
unmistakable.

## Avoid Hidden Allocation

Generated operations should not allocate unless allocation is inherent in the underlying operation requested by the
caller.

- Moving an existing `String` is not an allocation.
- Formatting should write directly to a formatter.
- Parsing should inspect borrowed slices.
- Checked transformations should consume and reuse owned storage.
- Preserving both an original and a mutated owned string generally requires copying and is not free.

Allocation behavior is API behavior and should be covered by tests where it is important.

## Error Types Stay Concrete

Typekin does not introduce generic validation-error types into every generated API. Doing so would spread extra type
parameters and bounds throughout construction, friendship, operations, and const code.

`error = ()` is the default: fallible results return the rejected raw value, an `Option` of it at `panic_at = nothing`
or for a friend whose value may not fit the raw type, or `()`. `error = Name` asks typekin to generate the error instead:
an enum carrying the raw value where one is returned today, and a zero-sized error with one fixed message where `()` is.
Both are concrete, non-generic, `Copy`, and available in `core`, and no `Result` grows: the opt-in buys a message and
`core::error::Error`, not a different cost model.

Messages are literals built at expansion, `{Type}: {what} {validation}`, the same text in panics, `message()`, and the
literal macro. They never format the bad value; only an error's `Display` writes it, when the caller asks.

A caller-supplied or crate-wide error type is left to the caller: combining errors from several types belongs in the
caller's own `From` impls, together with the call-site context that typekin cannot know.

## Serde Is an Explicit Call-Site Integration

Serde support is requested per type with `with = [serde]`.

No Cargo feature gives a type Serde support, and Typekin adds no hidden Serde dependency. By default, the generated
implementations call shared code that the consumer enables with the `facet_serde` feature. The consuming crate is
responsible for:

- enabling `facet_serde`, unless the declaration uses `without = external`;
- adding and configuring its own `serde` dependency;
- placing appropriate `cfg` attributes around macro use;
- avoiding conflicting manual or derived implementations.

This keeps dependency policy in the consuming crate and makes generated API changes explicit at the annotated type.

Deserialization is a construction boundary and must apply complete validation. Serialization exposes the type's
existing relation and does not mutate it. Serde support must remain compatible with `no_std` when the caller selects
compatible Serde and allocator settings.

## Bitflags Follow an Established Text Model

Typekin's bitflag text behavior follows the minimum retain-mode grammar of the `bitflags` crate instead of inventing
another format:

- known names are separated by ` | `;
- unknown bits are represented as hexadecimal;
- parsing accepts names and hexadecimal entries;
- unknown bits are retained;
- formatting and parsing round-trip all bits;
- formatting and parsing do not allocate.

Typekin preserves its own enum-plus-value model, validation, friendship, and const controls. Compatibility with the
established text grammar does not mean delegating its type model to another crate.

Serde bitflag representation is explicit: the `serde` key on the bitflag root selects it (see the `bitflag` API
documentation for its values). Its `auto` form follows `bitflags`, text for human-readable serializers and raw bits for
compact ones, and the selected form applies to both serialization and deserialization.

Unknown bits are retained when the value type permits them. Deserialization still applies nested integral validation.

## Opt-In Features Must Be Honest

An opt-in is not permission to silently weaken an invariant. It is permission to select a clearly documented contract
and accept its consequences.

Examples include:

- `with = [serde]` accepts a direct dependency on caller-visible Serde paths;
- operation flags select which generated behavior becomes part of the public API.

The same holds for generated `unsafe` code, which is off by default. The author of a type permits it with the overlay
`unsafe`. It lets LLVM see the domain and lets other types skip checks. It rests only on validations that have run and
on proofs that typekin's own tests verify once, as a compiler's are, and it is visible to rustc's `unsafe_code` lint at
the type's name. Its cost is that a value built outside its domain by user `unsafe` code becomes undefined behavior
rather than an invalid value. The author knows how values reach the type, so the author accepts that cost, for this type
only. Whoever runs the build has the last word for all types: `TYPEKIN_UNSAFE=always_forbidden` rules generated `unsafe`
out, and `always_required` asks for it everywhere.

Configuration is not free. Each type-wide key, each value of one, and each Cargo feature multiplies with the overlays,
`konst`, and `external`, and every combination it opens is API to test and document. A new one therefore needs a
workload the existing ones cannot express; a preference or a hedge is not enough. Where one choice for the whole build
serves, it is preferred to a choice on every type.

Unsupported combinations should fail during macro expansion with a diagnostic at the relevant configuration span. They
must not be ignored or silently downgraded.

A typekin type should not accept a key it doesn't use or doesn't allow changing its value. Where it does use a key, it
accepts it, whatever other families do with the same key.

## Totality Only When the Invariant Guarantees It

A float newtype is `Eq`, `Ord`, and `Hash` only when its validation rejects every NaN, its value field is private, so
no code outside the type can store one, and it cannot hold two values that compare equal yet behave differently: `-0.0`
and `+0.0`, whose reciprocals differ. Typekin decides this from the `domain` expression itself; a callback is opaque
and never makes a type total. Asking for totality on a type that can hold NaN or both zeros is a diagnostic, not a
silently weaker `Ord` that panics or lies. `normalized_float` earns totality by rejecting NaN and storing `-0.0` as
`+0.0`; `total_float` by ordering every bit pattern.

Where the raw type has no equivalent operation, such as checked float-to-integer conversion or a total order, the
generated code is compared against the best correct handwritten raw code and must be identical or better.

## Zero-Cost and `no_std` Are Core Constraints

Generated types remain transparent and add no runtime state. Small forwarding and conversion paths should inline,
avoid dynamic dispatch, and use `::core` where possible.

Text uses `::std` or `::alloc` according to explicit configuration. Optional integrations must not force `std` into an
otherwise `no_std` consumer.

Claims of zero runtime overhead require optimized assembly comparison where an equivalent primitive implementation
exists. Compilation and `#[inline]` alone are not proof.

## Shared Traits by Default

By default, a type implements shared traits from `typekin::facet`. Generic code can use those traits, and the compiler
checks their default methods once rather than once per generated type. Dispatch is static. The assembly comparisons
check that optimized calls match the corresponding primitive operations.

`without = external` generates the implementation locally. It needs `typekin::proof` but not `typekin-facet`. The
choice belongs to the declaration, not to Cargo feature resolution:

- the `facet` Cargo feature makes the shared traits available. `facet_std`, `facet_alloc`, and `facet_serde` provide the
  corresponding optional functionality;
- `typekin::prelude::*` brings the trait methods into scope. Stable `const fn`s stay inherent by default; with the
  `nightly` feature, a type with `konst = true` uses `const` traits;
- what the facet crate needs from a type is a public, documented trait item, so generic code can build and read any typekin
  type through the same validation;
- validation, storage, proofs, and anything whose shape follows the domain stay generated. The macro overrides a
  default method when a proof lets it omit a check.

## Constness Is Public API

By default, everything is `const` that typekin's minimum Rust version can evaluate in a constant; `konst = false` opts a
type out. Stable and nightly capabilities must not be conflated: what needs a nightly compiler, constness included,
exists only with the `nightly` feature, and no other feature may require a nightly gate.

Operations involving arbitrary closures, formatters, serializers, or deserializers are non-const unless Rust provides
the necessary language and trait support. Typekin should not promise constness that downstream code cannot actually use.

## Scope Discipline

New features should be evaluated against three questions:

1. Does this strengthen controlled construction, explicit relationships, or invariant-preserving transformation?
2. Can it preserve ownership, layout, allocation, constness, and `no_std` guarantees honestly?
3. Does it belong in Typekin rather than a general validation or newtype crate?

Features that fail these tests should not be added merely because they are convenient elsewhere. Typekin should deepen
its relationship-and-invariant model rather than become a collection of unrelated derives.
