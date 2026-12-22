# ADR 0020: Numeric operations, operands and outputs

- Status: Accepted

## Context

Subtracting two positions gives a displacement. Subtracting a displacement from a position gives another position. Both
expressions use `Sub` on the same left-hand type, but their results have different invariants. A generated
implementation for the first expression can prevent the author from defining the second if it claims too many right-hand
types.

## Decision

### Which subtraction belongs to the declaration?

The type author can express the common rule for positions once: subtracting two of them produces a displacement. Making
offsets another operand of that rule would assign the wrong output to `position - offset`. The latter is a different
operation, even though Rust spells both with `-`. It belongs in the author's own implementation.

A declaration chooses one arithmetic and output policy for its generated operators. Each enabled operator has a set of
admitted operands. For binary arithmetic and bitwise operations, same-type permissions and friend capabilities determine
that set (ADR 0024); they do not select different computations or outputs. A proof of validity is narrower: a result
guaranteed valid for two typekin types need not be valid for a typekin type and an unrestricted primitive.

### When the output becomes a value

Arithmetic takes place in the left operand's primitive. The output policy applies **after** that calculation. The
default result is a valid `Self`. Alternatively, `produce` returns the primitive result or passes it once to a
conversion, without first treating it as `Self`. For positions in `0..144` over `i32`, `10 - 50` yields a displacement
of −40, not an invalid position. A failed calculation supplies nothing to convert. Assignment replaces the left value
with the corresponding operator result, so it exists only for an enabled operator returning `Self` directly.

This is also why assignment cannot merely reuse any result that could be converted back. Turning a displacement into a
position would require an origin; silently choosing one would give `-=` a meaning that the corresponding subtraction
does not have.

### Leaving the second implementation possible

A blanket operator for every type satisfying a capability bound looks selective enough. Rust, however, has to rule out
overlap not just for today's implementations but also for implementations another crate is entitled to add. If the bound
mentions only the direction `D`, a crate defining a direction of its own can acquire that right without owning either
operand. Making the name of the bound hard to reach does not change coherence.

The type's crate owns operator eligibility. Inline implementations name each operand. Shared implementations can
cover a set of operands with one local bound keyed by the **complete type**, not just a marker parameter. For
`Position<D>` and `Offset<D>`, a downstream crate owning only `D` cannot establish eligibility between the two types.
This leaves `Sub<Offset<D>>` available to the author of `Position<D>` even when subtraction between positions uses
shared dispatch. A shared capability alone does not grant operator syntax.

The distinction is between a concrete family such as `Offset<D>` and an open parameter such as `E: Extra`. A type may
satisfy both the shared bound and `Extra`. Compiler comparisons found that the open implementation could coexist with
concrete operators but conflicted with the covered implementation. Sharing consequently leaves room for specific
additional operands, not for arbitrary intersecting families.

## Rejected alternatives

- **Blanket operators or comparisons over capabilities or bare markers.** A downstream marker owner could make
  implementations overlap. Capability sets can also intersect. A public dispatch trait would expose the mechanism
  without resolving the overlap.
- **Per-operand overlays or output conversions.** With current and voltage represented as `u16`, `300 * 300` overflows
  before conversion to a wider power type. A separate Rust implementation can widen both inputs first.
- **Validation as `Self` before conversion.** This rejects legitimate displacements. A primitive output by default for
  points would still not prevent unsigned subtraction from underflowing.
- **Independent assignment switches.** These allow an update with no corresponding calculation. A single opt-out
  suffices to exclude in-place updates.

## Consequences

Adding friends does not multiply the shared standard operator implementations. The cost is a coherence restriction: a
concrete unclaimed operand can coexist with the shared bound, but an open family such as `Sub<E> where E: Extra` can
overlap it. Concrete inline implementations leave room for such a family when their operands lie outside it. The author
of a separate operation also owns its validation and any assignment or checked form.
