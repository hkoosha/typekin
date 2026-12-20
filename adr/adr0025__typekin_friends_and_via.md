# ADR 0025: Implied friend checks and conversion via another type

- Status: Accepted

## Context

A source may establish some but not all of a target's validation. For example, values in `1..4` satisfy the range in
`1..10 & !{3}`, but the target must still reject `3`. Some sources publish no domain themselves but convert into a type
that does.

## Decision

`friend = typekin _(Small) -> Make` permits the target to omit checks implied by the source. The marker modifies
construction, including `Make` implied by another capability. It grants no capability and requires no containment.
`Within` requires a proof of full containment (ADR 0026). The two options are mutually exclusive. Under `checked`, the
marker alone does not admit `of`, even when all checks are redundant (ADR 0024).

Compare the source's published API facts against the target's accepted checks, including refinements. Skip a check only
when the source vouches for those facts and the implication holds. An unknown implication leaves the check in place; an
unvouched source undergoes full validation. `of` and `try_of` use the same decisions.

- **Integers.** Read the source's own raw value. For construction, reject values outside the target primitive before
  casting. If the friend also compares or computes, exact conversion is a proof obligation, not an optimization. Prove
  each top-level domain conjunct separately. An exhaustive 8-bit table can also establish const-callable checks.
  Evaluate a callback only on values that pass the domain and every preceding callback: earlier checks may protect an
  array index, for example. Otherwise use set inclusion and retain the callbacks.
- **Floats (F5).** Require exact conversion even for `Make` alone, using the same rules as `Within`. Test each
  representable conjunct separately; retain callbacks and any conjunct without an exact description.
- **Text.** Consume the source and preserve its contents when changing owners (ADR 0031). Skip a literal set test if
  every source literal is a member. Skip declarative constraints if every source literal satisfies them or if the
  source's length and character bounds entail them. Neither argument proves parsing or a user callback.

### Conversion through a known domain

`_(Reading) via Percent -> Within` first converts `Reading` into `Percent` with `Into`. The proof concerns `Percent`,
and the target uses the raw value of the converted `Percent`. Other granted operations use the same conversion. For
numeric friends, `via` also selects whose facts to use for `typekin` or whose scale to use for `Rescale` (ADR 0027). A
primitive intermediate contributes its full range; the `typekin` marker requires a wrapper.

## Rejected alternatives

- **Unverified source guarantees.** An `unsafe` friend capability or unchecked constructor would let the friend bypass
  arbitrary validation. The source vouches for its own facts; the target determines which checks those facts imply.
- **A custom conversion returning a raw value.** Even `Into` directly to the primitive can change the value. Facts about
  the original do not prove anything about that result.
- **Read individual inherent facts or rely on a separate trust marker.** Neither ties the exact facts used to skip a
  check to the owner's promise about those facts. A typed, vouched domain does both (ADR 0026).
- **Requiring containment or making `via` imply it.** This rules out useful partial overlap and confuses the choice of
  evidence with the operation requested.

## Consequences

A weaker published domain can cost runtime checks without invalidating a marked friendship. Losing evidence for required
exactness still fails compilation. A `via` proof does not guarantee that user-written `Into` code cannot panic; that
conversion remains the author's contract.
