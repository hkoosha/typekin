# ADR 0016: Saturation at the accepted domain bounds

- Status: Accepted

## Context

A volume represented by `u8` with domain `1..=100` should stop at 100 when increased from 90 by 20. Primitive saturation
alone gives 110. Clamping after ordinary addition is also insufficient: the addition can overflow before the clamp sees
it.

## Decision

The `saturating` overlay selects linear integer arithmetic. Saturate addition, subtraction, multiplication, division and
signed negation at the primitive's bounds, then clamp to the bounds of the **accepted** domain (`refine` where present,
ADR 0006). Use the same arithmetic for every admitted operand and corresponding assignment. The full primitive range
needs no second clamp.

Require a single known interval at every pointer width wherever this arithmetic applies. A callback can reject an
interior value, so callback validation cannot establish this condition. The interval also gives saturating range steps
their stopping points (ADR 0019).

For an exact integer result `x` and primitive range `[a, b]` containing the interval `[lo, hi]`,
`clamp(clamp(x, a, b), lo, hi) = clamp(x, lo, hi)`. A value beyond either primitive bound is already beyond the
corresponding domain bound. This covers signed `MIN / -1` as well as ordinary overflow. Every successful result
therefore satisfies the domain by construction. Building `Self` needs no second validation, independently of optional
closure proofs. Retain the debug assertion that checks the invariant.

Division by zero has no result to clamp. Under `checked` (ADR 0008), only division with a possibly zero divisor needs a
`Result`; the other saturating operations retain plain outputs. A same-type divisor cannot be zero when the wrapper
controls construction and its accepted domain excludes zero at every width. That fact does not extend to arbitrary
friend operands.

## Evidence

Optimized comparisons of addition and multiplication against hand-written primitive saturation followed by a clamp give
identical code on primitive storage. Enum storage can retain a write check at optimization levels `1`, `s` and `z`:
eliminating validation does not guarantee that the optimizer propagates a range through every storage conversion.

## Rejected alternatives

- **Store `Saturating<T>`.** Its bounds are the primitive's, not the domain's. Changing representation solves neither
  the second clamp nor constant evaluation.
- **Widen before clamping.** There is no wider primitive for `u128` or `i128`, and the nested clamps are exact.
- **Snap to the nearest valid value across holes.** Ties require an arbitrary policy and a predicate can require a
  search. A clamp is constant work precisely because every interior value is valid.
- **Clamp remainder and bitwise results.** Replacing a remainder or bit pattern by an endpoint destroys the meaning of
  the operation. The overlay omits these operators.

## Consequences

Saturation is an arithmetic policy, not a change to input validation or to named primitive methods. For the volume
example, `loud + step` yields 100, while `loud.checked_add(step)` returns `None` because 110 is invalid (ADR 0021).
Saturation deliberately loses information about how far the result crossed a bound.
