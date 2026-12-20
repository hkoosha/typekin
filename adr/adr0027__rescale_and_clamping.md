# ADR 0027: Integer rescaling and clamping constructors

- Status: Accepted

## Context

A channel and a percentage may represent the same quantity on different scales. Converting a channel value of `255` to
`100` requires changing scale; keeping a percentage within bounds requires clipping. Neither is an ordinary cast.
Handwritten formulas duplicate endpoints, can overflow before division and often disagree at ties.

## Decision

### Rescale between integer intervals

`friend = _(Channel) -> Rescale` grants `Percent::rescale(channel)`, not `Make`. Other capabilities can coexist without
changing their conversion. Use the source's raw value or that of a `via` intermediate (ADR 0025). For source interval
`[a, b]` and target interval `[c, d]`, compute

```text
c + (value - a) * (d - c) / (b - a)
```

Round once in the target's coordinates. The target chooses one policy for all sources: nearest with ties away from zero
(`half_away`, the default), `floor` or `ceil`. Thus a tie at `-1.5` rounds to `-2` by default, even though the offset
from `c` is nonnegative.

Require a compile-time proof of a single nonempty integer interval on each side at each pointer width. Endpoints alone
cannot exclude holes. Use the primitive's full range or the wrapper source's published API set (ADR 0026), not its
accepted extremes. A source needs two distinct endpoints. A singleton target gives a constant map. The target must
accept the entire destination interval, its full raw range if unrestricted. Reject a refined target: mapping to its
public range could produce a rejected value, while mapping to its accepted range would change the scale whenever the
refinement changes.

Use exact integer arithmetic through `u128` and `i128`, allowing a 256-bit intermediate product. The source span is
nonzero, and the offset is between zero and that span for every admitted input. The quotient therefore fits the target
span, and rounding cannot cross either endpoint. For an unvouched wrapper source, clamp the mapped result to the target
interval regardless of the published bound. This makes `rescale` infallible even under `checked`. Construct through
ordinary storage with a debug assertion, not a second validation.

### Clamp within one domain

Clamping uses the **accepted** interval, including `refine`: it promises a valid value, not a stable scale. Provide
`make_clamped(raw)` for a declared, provably contiguous domain with linear order. Preserve members and clip other inputs
to the nearest endpoint. This operation does not belong to nominal or circular overlays, flag sets or packed records.
For floats require a NaN-free interval and use representable endpoints (ADR 0023). An input NaN has no nearest endpoint,
so `make_clamped` panics and is absent on checked floats.

The integer constructor `from_f64_clamped` rounds half away from zero independently of `round`, saturates to the raw
type and clamps. Infinities reach the endpoints; only NaN gives `None`.

## Evidence

In the x86-64 rescale benchmark at optimization level 3, division in wide digits takes roughly 2–6 ns per call on wide
inputs or outputs, versus 184–209 ns for bit-at-a-time division. On a trusted narrow map, an unconditional clamp grows
primitive storage's 18 instructions to 21. Where storage checks the range on writes, that same clamp can instead
eliminate a panic branch (25 instructions to 21). The proof need not impose a clamp on every map.

## Rejected alternatives

- **`Rescale` implies `Make`.** A cast preserves a number, not its position on a scale. The two operations need
  independent authorization.
- **Floating-point maps or a smaller integer limit.** `f64` loses integer precision beyond 53 significant bits; a float
  scale also introduces rounding the exact conversion proofs cannot justify. Wide integer products avoid excluding large
  spans without imposing wide division on small ones.
- **Per-friend rounding and per-constructor flags.** Rounding is a convention of the destination. Domain shape and
  overlay semantics determine whether clipping is meaningful.
- **Embed the map and hull proof in each target or supply them only through facets.** The first repeats compilation; the
  second denies inline declarations the same proof. The shared proof library is independent of both strategies.
- **Clamping across holes or mapping NaN to an endpoint.** Either requires a policy the domain does not supply.

## Consequences

A refinement on the source may leave part of the scale unused. Exhaustive small signed and unsigned comparisons and wide
boundary cases matter for safety: a wrong interval or rounding proof can violate the representation invariant, not just
produce a slightly different number.
