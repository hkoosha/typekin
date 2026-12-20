# ADR 0016: Saturation at the accepted domain bounds

- Status: Accepted

## Context

A volume stored as `u8` accepts `1..=100`. Increasing 90 by 20 should stop at 100, but primitive saturation yields 110.
Tripling 90 can overflow before an ordinary product reaches a domain check.

## Decision

The `saturating` overlay bounds integer arithmetic by the **accepted interval**, including any refinement (ADR 0006).
Addition, subtraction, multiplication, integer division and signed negation yield the mathematical result limited to
that interval. The same bounds apply to every admitted operand and to assignment.

There are two tempting shortcuts. Computing in `u8` and then clamping can turn `90 * 3` into 14 before the clamp sees
it. Falling back to the upper bound on rejection fixes the example of 110 but turns `10 - 10` into 100 instead of 1. The
computation has to preserve **which side** of the interval the mathematical result fell on.

The interval has to be known and contiguous at every supported pointer width. A gap or an opaque validator could reject
a value between the endpoints. With no gaps, limiting a result first to the primitive range and then to the accepted
interval is exact: anything beyond a primitive bound is already beyond the corresponding domain bound. This also covers
signed `MIN / -1`. Every resulting value is valid by construction, independently of closure proofs.

Contiguity is what turns this into a definition rather than a heuristic. If 50 were forbidden, neither endpoint would
explain what to return for `25 + 25`. Choosing 49 or 51 would require an additional policy about interior holes,
unrelated to saturation at the ends.

Division by zero has no result to limit. Under `checked` (ADR 0008), only division with a possibly zero divisor requires
a `Result`. A wrapper that controls construction and excludes zero at every width rules out that failure for same-type
operands, but not for arbitrary friends.

## Rejected alternatives

- **`Saturating<T>` storage.** Its bounds are the primitive's. Domain saturation and constant evaluation would still
  need separate treatment.
- **Wider intermediate integers.** Neither `u128` nor `i128` has a wider primitive, and the two bounds suffice.
- **Nearest accepted value across gaps.** Equidistant values need a tie rule. With a predicate, finding a neighbour can
  require a search.
- **Saturation of remainders and bitwise results.** An endpoint need not be a remainder or preserve the requested bit
  pattern. These operators have no saturating form.

## Consequences

All increases that reach or exceed 100 give the same volume. The result cannot tell a caller whether the sum was exact.
Input validation and named checked arithmetic retain that distinction: `checked_add` rejects the sum of 90 and 20 rather
than returning 100 (ADR 0021).
