# ADR 0009: Validation and primitive arithmetic checks

- Status: Accepted

## Context

On a `u8` wrapper admitting `0..=200`, the sum of 200 and 100 wraps to 44 with overflow checks disabled. The wrapper can
reject an out-of-domain result, but it cannot distinguish this 44 from the sum of 40 and 4.

## Decision

### The primitive produces a candidate

The choice to allow wrapping in an ordinary addition belongs to the crate compiling the expression. A fresh overflow
test inside the wrapper would make the wrapped expression behave differently from primitive Rust in that crate. Testing
`debug_assertions` would not reproduce the primitive's behavior either: Cargo can enable overflow checks without debug
assertions, or the reverse.

Ordinary operations therefore retain Rust's checks and diagnostics in the consumer, even when code is shared (ADR 0038).
Overflow and excessive shifts follow `overflow-checks`. Not every primitive failure is configurable: integer division by
zero and the signed minimum divided by minus one panic even with overflow checks off. Invalid string indices and
character boundaries likewise remain errors of the underlying operation.

### The wrapper decides whether it may store that candidate

With wrapping permitted, 44 is a legitimate candidate. By contrast, `200 + 1` does not overflow, but 201 is never a
legitimate value of this wrapper. Letting validation disappear in an optimized build would admit it exactly where a
conversion or storage choice might rely on its impossibility. A debug assertion can check the conclusion of a proof; it
cannot supply the proof (ADR 0005).

Validation is therefore independent of the build profile. A caller who needs to distinguish the two ways of obtaining 44
needs a stronger arithmetic contract, not stricter validation. Sequential arithmetic detects overflow in every profile,
and `checked` reports failures instead of panicking (ADR 0008).

## Rejected alternatives

- **A lax level or debug-only validation.** Release builds would need a weaker model of valid values for storage,
  conversions and proofs.
- **A strict level with prechecks for every Rust operation.** This duplicates Rust's failure rules and adds work even
  where the consumer deliberately disabled overflow checks.
- **Overflow policy inferred from debug assertions.** Rust permits the two settings to vary independently.
- **A single scale for validation, arithmetic and reporting.** Wrapping defines what value an operation produces;
  reporting determines how failure reaches the caller. Neither determines which values the wrapper can hold.

## Consequences

The same domain guarantee holds across profiles, but ordinary arithmetic can panic in one build and produce a valid
wrapper in another. Excluding overflow as the origin of 44 requires an arithmetic guarantee, not a narrower domain.
