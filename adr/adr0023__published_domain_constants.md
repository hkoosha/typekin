# ADR 0023: Numeric domain extremes and text

- Status: Accepted

## Context

Choosing a default or reporting a range requires values the constructor accepts. A separately maintained range can
diverge from the declaration. The public bounds used in conversion proofs can also be too broad when a refinement
excludes either endpoint.

## Decision

Expose `min()`, `max()` and `text()` as constant, optional accessors on the numeric `DOMAIN` of ADR 0026. They return
the least and greatest accepted values as wrappers and the corresponding set expression as written. With `refine`, these
describe the accepted domain rather than the public set used for proofs (ADR 0006). For example:

```rust
use typekin::prelude::*;

#[typekin::integral(domain = 1..=1023)]
struct Port(u16);

const LOW: Port = Port::DOMAIN.min().unwrap();
const RANGE: &str = Port::DOMAIN.text().unwrap(); // "1..=1023"
```

Publish both extremes together, without a flag, in every mode. With unrestricted input they are the primitive integer
bounds or the two float infinities, with no text. If membership of either extreme cannot be established, return `None`
for all three. A callback, for instance, can reject a written endpoint or every member.

For integers use the outermost members of the exact set at the target pointer width, even across holes. A counter's
`FIRST` agrees with `min()`. For floats use numeric members, never NaN. Evaluate endpoints and adjacent representable
values in the subject's precision where membership is constant between breakpoints. Thus `0.0..1.0` on `f32` ends at
`1.0_f32.next_down()`. Widening before classification can mistake a subnormal for a normal value. Prefer `+0.0` when
both zeros qualify. NaN alone has no numeric extremes.

## Rejected alternatives

- **Inherent `MIN`, `MAX`, `DOMAIN` and a separate `Bounded` trait.** These reserve names, collide with flag variants
  and give generic code a second, facet-dependent interface to the same facts.
- **A `domain_consts` switch or an error for unknown bounds.** Either would require the declaring crate to determine
  whether callers need the bounds. Optional accessors allow the same interface for flag values and unrestricted
  wrappers.
- **Text alone or guessed endpoints.** A partial predicate misstates acceptance. A float lens or multiple test can
  change truth between candidate points; sampling cannot justify constructing a value without validation.

## Consequences

A caller can require an extreme by unwrapping in a constant and get an error at that use. Neither the endpoints nor what
lies between them establishes the public source domain or proves that an interval has no holes.
