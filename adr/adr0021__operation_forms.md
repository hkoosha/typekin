# ADR 0021: Regular operations and checked methods

- Status: Accepted

## Context

A caller may expect one addition to fail and regard every other failure as a bug. Choosing a different error policy for
the entire wrapper should not be necessary to test that one sum. Primitive checked arithmetic also misses failures
specific to a wrapper: a representable result can lie outside its domain.

## Decision

Give an operation one regular form and, where meaningful, a `checked_*` method. Use the trait as the regular form when
one exists, otherwise use the named method. Do not shadow a trait with a same-named inherent method. For example, an
ordered float wrapper uses `Ord`'s `min`, `max` and `clamp` rather than competing float methods. Named bitflag set
operations also serve compiler baselines that allow constant methods but not constant operators (ADR 0028).

The checked method returns `Option<T>` where `T` is the successful value, not the regular form's entire return type. It
checks arithmetic preconditions before computing and requires any constructed wrapper to be valid. Overflow, division by
zero and rejection of a computed value all give `None`, in every build. This follows primitive checked arithmetic even
if the regular operation wraps or saturates. A `produce` conversion applies only to a successful raw calculation (ADR
0020). A target that is itself an `Option` or `Result` remains an ordinary value inside the outer `Option`.

The `checked` overlay governs regular forms (ADR 0008), not the meaning of `checked_*`. For example, with a domain of
`1..=100`, the sum of 90 and 20 fits in `u8` but fails validation. `checked_add` gives `None` whether `+` panics on that
failure or reports the rejected 110 in a `Result`. It never returns `Option<Result<Wrapper, Error>>` merely because the
overlay is present.

Select checked operator methods for enabled operators that can fail for some admitted operand, including primitive
panics and validation. Decide this **before** optional proofs. A method covers the operator's generated operands and
follows its constness. `with = checked_all` includes otherwise infallible eligible methods, not missing operators.
Assignments have no checked twin: check the calculation before replacing the value.

A named primitive method's checked counterpart belongs to the same method group (ADR 0022). Prefer core's own spelling
and semantics, extended to validation. Where a value-producing integer method lacks a primitive counterpart, a checked
twin can guard its preconditions and validate the result. Do not mechanically wrap arbitrary signatures such as tuples
or already optional results. Shared facet groups supply their checked twins together; inline methods can omit infallible
twins unless requested. The counter's `checked_next` belongs to the counter role, not to addition or a primitive method
group.

## Rejected alternatives

- **Change the regular return type whenever a proof succeeds.** A proof-budget change would break callers. Proofs remove
  work, not the need for a stable signature.
- **Add `try_add` or an inherent `add` beside `Add`.** The first duplicates core's checked vocabulary; the second wins
  method lookup and can make `a.add(b)` disagree with `a + b`. Reserve `try_` for construction and conversion.
- **Offer checked arithmetic only for `Self`.** A caller using a friend operand would have to reproduce the friend
  conversion and validation. A separate private function per operation adds another call boundary without solving this
  mismatch.
- **Offer only a saturating counter increment.** Returning the original value does not explicitly report exhaustion.
  `checked_next` lets callers branch without changing the entire wrapper's reporting policy.

## Consequences

A checked method deliberately erases the cause of failure. Use the reporting overlay when that distinction matters.
Disabling primitive method groups does not remove checked operator methods. Shared trait methods require the trait in
scope, for example through `typekin::prelude::*`; operator syntax does not.
