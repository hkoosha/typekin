# ADR 0024: Target-owned friendship

- Status: Accepted

## Context

Two wrappers over `u32` can interpret the same source differently. A single `Into<u32>` cannot express both
interpretations. Even when conversion is unambiguous, permission to compare a value need not grant permission to
construct a wrapper or add to it.

## Decision

The target chooses its friends. Each source supplies one consuming conversion to the target's **relation**, such as its
raw integer or text owner. The target alone turns that relation into a valid instance. Capabilities say which operations
may use the conversion.

For example, a percentage stored as `u16` can accept a sensor sample for construction while allowing a `u8` only for
comparison. Neither permission defines a global conversion between those types.

```rust
struct Sample(u16);

fn sample_value(sample: Sample) -> u16 {
    sample.0
}

#[typekin::integral(domain = 1..=100, friend = [_(u8) -> Rel, sample_value(Sample) -> Make])]
struct Percent(u16);

fn main() {
    let reading = Percent::of(Sample(75));
    assert!(reading > 50u8);
}
```

A named conversion always runs. `_(Source)` selects the implicit conversion, normally a primitive cast or `Into`. The
conversion itself is infallible by contract. If it needs to report a failure, use `TryFrom` instead.

### Construction and operands

`Make` grants construction. **With or without `checked`, `try_of` accepts `Make` friends** and reports the same
rejection as the target's `try_make`. This reports target rejection, not a failure channel for the conversion. Ordinary
`of` panics on rejection. Under `checked`, `of` accepts only `Within` friends, whose conversion must be proven not to
fail validation (ADR 0008, ADR 0026). The `typekin` marker can save checks but grants no such permission (ADR 0025).
`Rescale` grants a different operation, not `Make` (ADR 0027).

`Math` admits right-hand arithmetic operands and implies `Make`; on integers it also implies `Bit`. Integer `Bit` admits
bitwise operands and implies `Make`. These operations can already reproduce an operand with a suitable identity. Do not
make the permission depend on whether the identity is valid: implied construction still validates. `Rel` grants
comparison alone. Comparisons borrow their operands, so the consuming conversion requires a `Copy` friend. Implicit
primitive casts for operands must be lossless at every supported pointer width. Construction alone can reject an
out-of-range integer before casting, never validate a truncated value. Ordinary float construction can round.

Numeric overlays determine the raw primitive's operand permissions. Declarations add permissions, never revoke an
overlay's grants. Unvalidated wrappers also accept losslessly convertible primitives for construction. A wrapper can
construct from itself; same-type arithmetic and bitwise operations are separate choices. Text friendship grants
construction only. A flag enum grants `Bit` for enum-left operations without construction; its value type uses integer
friendship. A packed record's raw core offers no friend constructors.

### Protocol ownership

Use shared facet traits with a token that only the target's declaration can name, or local traits inline (ADR 0038). The
token distinguishes protocols but does not fully seal a public trait. A downstream type can implement it for **every**
token and reach constructors or checked methods through default dispatch. The defaults validate. This grants neither
operator syntax, which requires local eligibility (ADR 0020), nor access to unchecked construction. Proofs that skip
validation apply to named operands, never to an arbitrary capability holder.

Conversion consumes the friend so an owned buffer can move without a hidden copy.

For a user-defined target, standalone `friends` lets the author name the relation and define capabilities and their
visibility. Each capability exposes the conversion. Every friend, including the relation itself, gets `Make`; `of`
passes the converted value to the author's `of_parts`. This protocol has no target rejection to report. Repeated
declarations can combine disjoint capabilities only if they agree on the conversion.

## Rejected alternatives

- **Marker traits, access levels or generated `From` impls.** A marker supplies no conversion, bundles overgrant, and
  `From` precludes a fallible `TryFrom` for the same pair. An inverse or split capability likewise takes the decision
  away from each destination.
- **Borrowed forwarding or one conversion per capability.** Borrowing can force allocation. Competing conversions make
  the meaning of `of` depend on declaration order.
- **Make conversion itself fallible or imply construction from comparison.** The first confuses source conversion with
  target rejection. The second lets a type used only as a comparison threshold construct values.
- **Replace the primitive's permissions when it is named.** Adding a comparison could unintentionally revoke an
  arithmetic capability granted by the overlay.
- **`try_of` only under `checked`.** Reporting a bad input should not change arithmetic throughout the type.
- **Automatic reverse operations.** These can overlap the other type's impls or imply an unintended meaning. Even
  `PartialEq<Wrapper> for u8` can make `byte == "5".parse().unwrap()` ambiguous in a crate that never names the wrapper.
  Reverse comparisons require `primitive_left` and apply only to the raw primitive with `Rel`.
- **Separate constructor attributes and protocol switches.** Independently scoped attributes cannot share private traits
  without exposing extra names. Disabling a trait required by a granted operation leaves an unusable API.

## Consequences

A friend can participate without adding a global conversion. Callers must choose which target to construct, give up
ownership of non-`Copy` inputs and distinguish a rejected value from a broken conversion contract.
