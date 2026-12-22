# ADR 0025: Implied friend checks and conversion via another type

- Status: Accepted

## Context

Every member of `1..4` passes the range check in `1..10 & !{3}`, but `3` still fails the second check. Requiring full
containment would discard evidence for the range. Moreover, a reading may only acquire a known range when converted to a
calibrated value.

## Decision

### What partial knowledge buys

In the example, a test of the lower and upper bounds can never fail, but the exclusion of 3 can. Insisting on a proof
for the complete target would put both tests back. Conversely, testing only the endpoints and treating the conversion as
infallible would create exactly the forbidden value. The useful unit of reasoning is one condition of the target, with
the conditions before it already satisfied.

The `typekin` marker authorizes **partial** use of a source's published domain. It changes neither the rights of a
`Make` friend nor the target's rejection behavior. Unlike `Within` (ADR 0026), it requires no proof of full containment.
The two are mutually exclusive. Even complete elimination of checks does not grant `of` under `checked`.

This difference persists even when a particular version of the source happens to pass every test. Widening that source
can require more work at run time, but the caller has already agreed to handle rejection. A `Within` caller made no such
agreement.

Each omitted check requires an implication from vouched source facts to that part of the target's accepted validation,
including refinements. Unknown implications leave checks in place; unvouched inputs undergo full validation. Both
reporting and panicking construction apply this rule. An implication for a callback is conditional on the checks
preceding it: a callback that indexes an array may only be defined for values inside an earlier range.

For instance, a lookup defined only for indices below 10 can follow a range check. Trying the lookup on 12 to decide
whether it always succeeds would panic in the proof even though the constructor would reject 12 before calling it.
Evaluating only the surviving inputs is part of the meaning of the predicate, not just a way to save work.

### Which value the evidence describes

The evidence concerns the **value actually converted**. Numeric friends use their own raw value. Integer construction
can reject an out-of-range input before a cast; operand use requires a proof of fit. A marked conversion to float
requires exactness even for construction, since validation after rounding would concern another number. Text evidence
survives a change of owner because the contents are unchanged (ADR 0031). Literal, length and character constraints can
establish declarative checks, not parsing or user callbacks.

An arbitrary calibration function breaks the link between the original number and the number the target sees. Yet the
calibration itself may return a percentage that has already been checked. That gives the target a new source of evidence
without asking it to reason about the calibration algorithm.

For a numeric friend such as `_(Reading) via Percent -> Within`, `Into<Percent>` supplies both the value and the type
whose facts apply. All granted operations use that intermediate. It can also supply the evidence for `typekin` or the
source scale for `Rescale` (ADR 0027). A primitive contributes its whole range; `typekin` needs a typekin type.

## Rejected alternatives

- **Unverified source guarantees.** An `unsafe` friend capability or unchecked constructor would let the friend bypass
  arbitrary validation. The source vouches for its own facts; the target determines which checks those facts imply.
- **A custom conversion returning a raw value.** Even `Into` directly to the primitive can change the value. Facts about
  the original do not prove anything about that result.
- **Individual inherent facts or a separate trust marker.** Neither binds the evidence to its owner's promise about
  those particular facts.
- **Mandatory containment or implicit containment through `via`.** Partial overlap would be unusable, and choosing a
  source of evidence would also grant a conversion right.

## Consequences

Weaker source facts can add runtime checks without invalidating a friendship, unless they were needed for exact
conversion. A proof about `Percent` cannot rule out a panic in the author's conversion from `Reading`.
