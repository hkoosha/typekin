# ADR 0009: Type invariants hold in every build; primitive checks follow Rust

- Status: Accepted

## Context

A valid value and a mathematically correct result are different guarantees. For a `u8` wrapper admitting `0..=200`,
ordinary addition of 200 and 100 can overflow to 44 when overflow checks are disabled. The result belongs to the domain.
Validating it cannot tell the caller that the addition overflowed.

## Decision

**Enforce the wrapper's contract in every build.** Every generated safe path that creates a value checks the invariant
or establishes that it holds. A proof can discharge a check; a build profile cannot. A debug assertion on a proven path
tests the reasoning, not a precondition that disappears in release builds (ADR 0005, ADR 0011).

**Leave ordinary primitive operations to Rust.** Unless the declaration selects different semantics, compute as the
consumer would on the raw value. Overflow and excessive shifts follow `overflow-checks`. Integer division by zero and
signed minimum divided by minus one panic independently of that setting. String edits likewise retain Rust's index and
character-boundary checks. Do not duplicate these checks just to change their messages.

An explicit arithmetic or failure policy is part of the type's contract, not a request to change the build. For example,
sequential arithmetic must detect overflow regardless of profile, and `checked` reports arithmetic failures in every
build (ADR 0008). Shared implementations must preserve the consumer's arithmetic behavior (ADR 0038).

## Rejected alternatives

- **A lax enforcement level or debug-only validation.** A release build could contain values that invalidate the
  assumptions behind storage, conversions and proofs. It would need a second, weaker type model.
- **A strict level that prechecks every Rust operation.** Reimplementing primitive checks adds work and duplicates
  Rust's failure rules. A consumer can enable overflow checks or choose a type with explicit arithmetic semantics.
- **Infer overflow policy from debug assertions.** The two settings are independent. Emitting ordinary arithmetic
  respects the actual policy without guessing.
- **One scale for checking, arithmetic and reporting.** Wrapping defines a result; reporting determines what to do when
  there is no result. Neither is a weaker degree of validation.

## Consequences

The domain is a sound basis for reasoning across build profiles. The result of ordinary machine arithmetic need not be
identical across profiles. A caller who cannot accept 44 in the example must choose overflow behavior explicitly;
tightening validation alone is insufficient.
