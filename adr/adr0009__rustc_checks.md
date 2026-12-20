# ADR 0009: Validation and primitive arithmetic checks

- Status: Accepted

## Context

Domain validation cannot detect all arithmetic overflow. For a `u8` wrapper admitting `0..=200`, adding 200 and 100 with
overflow checks disabled produces 44. This result satisfies the domain even though the mathematical sum exceeds the
primitive range.

## Decision

**Wrapper invariants.** In every build, each generated safe path that creates a value checks the invariant or
establishes it by proof. Build settings cannot disable validation. A debug assertion on a proven path checks the proof's
conclusion; the proof must hold independently of that assertion (ADR 0005, ADR 0011).

**Primitive operations.** Unless the declaration selects different semantics, use the same operations as the raw type in
the consuming crate. Overflow and excessive shifts follow `overflow-checks`. Integer division by zero and signed minimum
divided by minus one panic independently of that setting. String edits retain Rust's index and character-boundary
checks. Preserve the existing checks and their messages.

**Explicit policies.** Sequential arithmetic must detect overflow regardless of profile, and `checked` reports
arithmetic failures in every build (ADR 0008). Shared implementations must preserve the consumer's arithmetic behavior
(ADR 0038).

## Rejected alternatives

- **A lax enforcement level or debug-only validation.** A release build could contain values that invalidate the
  assumptions behind storage, conversions and proofs. It would need a second, weaker type model.
- **A strict level that prechecks every Rust operation.** Reimplementing primitive checks adds work and duplicates
  Rust's failure rules. A consumer can enable overflow checks or choose a type with explicit arithmetic semantics.
- **Infer overflow policy from debug assertions.** The two settings are independent. Emitting ordinary arithmetic
  respects the actual policy without guessing.
- **One scale for checking, arithmetic and reporting.** Wrapping determines the result of an overflow. Reporting
  determines how an operation indicates failure. Both policies still require validation of constructed values.

## Consequences

The domain is a sound basis for reasoning across build profiles. The result of ordinary machine arithmetic need not be
identical across profiles. A caller who cannot accept 44 in the example must choose overflow behavior explicitly;
tightening validation alone is insufficient.
