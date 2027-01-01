# ADR 0998: A configurable path to facet traits and proofs

- Status: Rejected

## Reason for rejection

Choosing where to find a trait must not give safe code the authority to decide whether an unchecked write is valid.
`external_path` gives the caller both choices. A module can re-export the genuine traits and domain types but supply a
proof function that returns an incorrect answer. Rust checks the function's signature, not the implication it claims.

## Context

A crate may rename its `typekin` dependency or expose the facet traits through a local module. The proposed
`external_path = PATH` lets a declaration name those traits at `PATH` and find the proof implementation at
`PATH::proof`. This looks like a convenience for name resolution. The generated code also uses the answer to a proof
as a safety precondition (ADR 0011).

## Why a genuine source is not enough

A percentage in `0..=100` can vouch for its domain truthfully (ADR 0026). A count in `1..` stored as `NonZeroU32`
accepts every such percentage except zero. For a `Make` friend, the target may omit validation only if the source
vouches **and** every source value satisfies the target's domain (ADR 0025). The vouch establishes the first fact,
not the second.

If the selected `int_implies` incorrectly answers yes, the generated conversion takes the proven construction path. With
generated `unsafe` code and debug assertions off, zero can reach `NonZeroU32::new_unchecked`. That violates Rust's
validity rules. The caller need not write an `unsafe` block or make a false vouch. A debug check cannot establish the
precondition in a build that omits it.

## Decision and consequences

Generated code names `::typekin::proof` in every mode and `::typekin::facet` when it uses shared traits. The
`external` flag controls sharing, not which implementation decides a proof. A consumer must make the trusted facade
available as `typekin`. A local re-export can still shorten imports, but a declaration cannot redirect generated code
through it. Fixed paths do not authenticate a replacement dependency.
