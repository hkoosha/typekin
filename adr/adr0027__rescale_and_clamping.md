# ADR 0027: Integer rescaling and clamping constructors

- Status: Accepted

## Context

A channel reading of `128` on a `0..=255` scale represents about `50` percent. Clipping `128` to the percentage range
instead gives `100`. The distinction matters when a refinement changes which percentages the target accepts.

## Decision

### Which quantity is invariant?

The channel's midpoint is about halfway along either scale. Keeping the number 128 and only changing its units would
make even moderate brightness look like full brightness. Conversely, a user typing 80 percent into a bounded control
expects 80 back, not the result of mapping 80 from the entire byte range. These are different contracts even though both
conversions always produce a bounded number.

**Rescaling preserves relative position.** `Rescale` is an independent friend capability, not a grant of `Make`. The map
from `[a, b]` to `[c, d]` is `c + (value - a) * (d - c) / (b - a)`, rounded once in the destination's coordinates.
Rounding belongs to the destination across all sources: nearest with ties away from zero by default, or floor or
ceiling. Thus a tie at `-1.5` rounds to `-2` by default even when the offset from `c` is positive.

Rounding the offset before adding `c` would turn that negative tie into a different answer. Rounding the fraction before
multiplication would be worse: almost every input would collapse onto an endpoint. Exact intermediate arithmetic is
therefore part of the definition. Even though the final answer fits the destination, the product of two 128-bit spans
can require 256 bits.

Both scales are provably contiguous integer intervals at every pointer width. The source scale is its published domain,
or the full primitive range. It needs two distinct endpoints; a singleton destination gives a constant map. The
destination accepts its entire scale. A refined destination would either reject some outputs or change the map whenever
its private acceptance changed, so it cannot offer `Rescale`.

The same reasoning explains the asymmetric singleton rule. There is no fraction of a zero-length source span, whereas
every fraction of a zero-length destination span leads to its sole value. A hole inside the destination would leave no
answer for some fractions without an additional rule for crossing the gap.

For an admitted input the fraction of the source span lies in `[0, 1]`. Exact arithmetic, even for 128-bit inputs, keeps
the rounded result between the destination endpoints. This justifies construction without validation. An unvouched
source does not establish that bound, so the mapped result is clamped to the destination interval. Rescaling remains
infallible under `checked`.

### When only the endpoints matter

Clamping needs no source scale. Changing the private upper bound from 100 to 90 leaves an input of 80 untouched, whereas
rescaling to that new bound could move every interior value. A refinement can therefore legitimately affect a clamping
constructor.

**Clamping preserves members.** `make_clamped` clips to the **accepted** interval, including any refinement. It requires
a declared, provably contiguous domain with linear order, excluding nominal and circular types, flag sets and packed
records. A float interval has representable endpoints and excludes NaN. A NaN input causes a panic, so checked floats
have no such constructor. For an integer destination, `from_f64_clamped` rounds ties away from zero independently of the
rescale policy. Infinities reach the endpoints and only NaN has no result.

## Rejected alternatives

- **Construction rights from `Rescale`.** A cast preserves a number rather than its position on a scale.
- **Floating-point maps or a smaller integer limit.** `f64` loses precision beyond 53 significant bits. Exact wide
  products accommodate the full integer range without introducing another rounding step.
- **Per-friend rounding or per-constructor switches.** The same destination could assign different values to the same
  fraction, or offer clipping where its order gives no meaning to an endpoint.
- **Per-target or facet-only scale proofs and maps.** One repeats the proof machinery for each type; the other excludes
  inline targets from the shared proof rules (ADR 0026).
- **Clamping across holes or mapping NaN to an endpoint.** Neither case has a unique answer set by the interval.

## Consequences

A source refinement can leave part of the scale unused without changing other readings. Distinct readings can round to
the same result. Exact wide maps can require a product twice the width of either input.
