# ADR 0025: Implied friend checks

- Status: Accepted

## Context

Every percentage is a valid score out of 200. Checking a percentage again when it becomes a score cannot find anything.
A percentage that becomes a non-zero count still needs its check, since `0` is a percentage.

## Decision

### What `Make` may skip

`Make` promises a valid result, not that a check runs. Where the facts a `friend` vouches for establish the target's
validation, running it again would only cost time. **A `Make` friend skips validation when the source's domain lies
within the target's, and otherwise validates everything.** The answer is decided once, during compilation.

The two outcomes differ in cost, never in the values accepted. Widening the source later can bring the check back, but
the caller has already agreed to handle rejection. A `Within` caller made no such agreement: there a failed proof is a
compile error (ADR 0026). This is also why a complete proof does not grant `of` under `checked`.

User functions are opaque, so a target with functions is always validated in full, except that text keeps its
declarative constraints apart from its parser and functions: a skipped scan of a long text is worth the distinction,
while a number's remaining comparisons are not.

### Which value the evidence describes

The evidence concerns the **value actually converted**. A `friend` uses its own raw value, so its facts apply. The
result of a `mapped` function is another value about which nothing is known, even if the function returns the raw value
itself; it is always validated (ADR 0024).

Integer construction can reject an out-of-range input before a cast. Comparison and arithmetic have no way to reject, so
they require a proof that every value fits. A conversion to float requires exactness even for construction, since
validation after rounding would concern another number. Text evidence survives a change of owner because the contents
are unchanged (ADR 0031). Literal, length and character constraints can establish declarative checks, not parsing or
user functions.

## Rejected alternatives

- **Skipping each implied condition on its own.** In `1..10 & !{3}`, a source of `1..4` proves the range but not the
  exclusion. For numbers this saves at most a comparison or two and needs a separate proof per condition.
- **A marker that asks for skipping.** The result is the same either way, so the marker would only make the slower
  behavior the default.
- **An intermediate type that supplies the evidence for a custom conversion.** Converting to that type first, in
  ordinary code, says the same thing without a second grammar.
- **Unverified source guarantees.** An `unsafe` friend capability or unchecked constructor would let the friend bypass
  arbitrary validation. The source vouches for its own facts; the target determines which checks those facts imply.

## Consequences

A source that publishes fewer facts can add runtime checks without invalidating a `Make` friend, unless they were needed
for an exact conversion. Whoever needs the check gone for certain asks for `Within`.
