# ADR 0006: Public and accepted integer domains

- Status: Accepted

## Context

A producer of percentages promises a `u8` no greater than 100 but accepts only `0..=63`. Its values fit in six bits, so
bitwise OR always gives another accepted value. The same claim about the public range is false: `64 | 63` is `127`. One
set cannot express both the producer's reason to omit a check and the consumer's guarantee.

## Decision

### A source promises an upper bound, not a constructor

If the producer published `0..=63`, another crate could put the percentage in a six-bit field (ADR 0029). Accepting `64`
later would then break the record even though the advertised quantity has always been a percentage. Publishing `0..=100`
keeps the seven-bit requirement visible. The producer can still use six bits in its own storage while its actual values
fit. These are different promises about the same numbers.

For an integer-backed type, including a bitflag value, the **API domain** consists of `domain` and the root `valid`
callbacks. The **accepted domain** coincides with it unless `refine` says otherwise. In
`domain = ..=100, refine = ..=63` the refinement restricts construction, not what other types may assume. This
distinction is especially useful for an opaque condition such as primality: a private check can restrict inputs to
primes without depriving a consumer of a usable upper bound.

### Why refinement needs a proof

Merely testing both sets would ensure containment, but it would silently give a mistaken refinement a different meaning.
A refinement specifies the set the author intends to accept. Its set therefore replaces the public set in validation,
retaining the root callbacks and adding any private ones. The substitution requires proof at every pointer width that
nothing accepted escapes the public bound.

A set alone needs exact inclusion. With a private predicate, the question can be smaller than analyzing the predicate
itself. If the proposed range ends at 101 and the public range ends at 100, the only disputed value is 101. Proving that
validation rejects it suffices; testing a sample from the overlap would say nothing. Where the exceptions cannot all be
settled within the proof budget, the refinement is unavailable.

### Why a public operation can need both domains

A conversion *out* is promised from the public bound. A conversion *in* has to satisfy the actual constructor. An
operation on the same type plays both roles. The OR example is closed only over accepted inputs. Conversely, division
can preserve `0..=100` yet produce zero from `1 / 2` outside a refinement of `1..=100`. A public closure guarantee
therefore needs both arguments (ADR 0005).

## Rejected alternatives

- **Publication of the refinement or conversions based on it.** A change of private validation could break consumer
  proofs. A private callback could even obscure a bound that the public range establishes on its own.
- **An implicit full-range API domain.** It gives consumers no bound beyond the primitive type.
- **Set inclusion alone, or sampled callback results.** The former duplicates restrictions already imposed by callbacks.
  A single exception missed by sampling can invalidate a consumer's unchecked construction.
- **Callbacks inside the set algebra.** Union and complement would need evaluation rules for opaque calls.
- **Float refinement.** Interval containment does not provide bounded enumeration of callback exceptions across signed
  zeros and NaNs, and floats lack the same integer storage benefits.

## Consequences

Consumers can lose a conversion that would fit every accepted value. In exchange, a change to `refine` can alter
successful inputs, reported extremes and storage layout without changing the bound on which those consumers rely.
