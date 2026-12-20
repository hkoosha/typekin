# ADR 0039: Test the contract where it is observable

- Status: Accepted

## Context

The product of a procedural macro is a program compiled in somebody else's crate. A plausible expansion can fail privacy
checks, grant an unwanted trait, allocate on rejection or lose constness. Conversely, seeing one consumer program work
says little about the soundness of a proof over an entire domain. Each claim needs an observation that can distinguish
the intended behavior from a plausible failure.

## Decision

Use the least expensive test boundary that directly observes the claim. Give each behavior one primary home.

- **Consumer tests by default.** Exercise declarations through the public crate, including ownership, layout, allocation
  and use in constants. Assert absence at compile time where possible: a test for an absent method must fail if the
  method becomes available. Use test-specific declarations with the visibility the case requires.
- **Unit tests for otherwise invisible decisions.** Check macro diagnostics, private analyses and necessary token
  properties here. Compare the proof engines used by generated code with independent reference evaluations. A sweep over
  possible operands checks a soundness claim that a handful of consumer examples cannot establish.
- **Separate crates for compiler and environment boundaries.** Use them when the observation requires a compiler
  rejection, a particular crate attribute, another dependency graph, toolchain or target. Compile far enough to trigger
  the obligation: type checking alone cannot exercise every generic instantiation.
- **Dedicated evidence for safety and cost.** Exercise unsafe paths under Miri alongside the proof checks (ADR 0011).
  Test claims of erasure against optimized machine code (ADR 0040), separately from compilation success.

Verify compiler compatibility at the claimed minimum, not just on a newer toolchain. For a stable `konst` milestone,
exercise a constant call that distinguishes it from its predecessor and keep the earlier capabilities working. A
representative consumer proves the distinction; every wrapper need not gain a method at every milestone (ADR 0010).

### A failure must have the right cause

Keep successful and intentionally rejected programs separate. Batch compatible cases to share compilation, but attribute
each diagnostic to its own case using the primary source location. A rejection requires the expected error there and no
unrelated errors. A dependency failure or an error outside the cases invalidates the batch. Negative controls must show
that the harness detects these distinctions.

Isolate fixture builds from caller flags and concurrent writes. Share work within a run without requiring unrelated
builds to share mutable output. Give distinct behaviors independently named tests so a failure identifies the broken
contract rather than a position in a list.

### Separate fast feedback from full evidence

The default test run includes environment-dependent checks. A deliberately selected fast set omits expensive builds and
instrumentation. A selected test never succeeds by skipping a missing prerequisite. Exercise interactions at the
boundary where they matter: for example, a successful cross-mode proof needs a producer and a consumer, not two isolated
tests that each compile a wrapper (ADR 0041).

## Rejected alternatives

- **Expansion snapshots as the primary contract.** They pin incidental spelling and order without establishing what Rust
  or a downstream caller can do with the expansion.
- **A new crate for every assertion.** It repeats dependency and compiler work even for ordinary type-system checks.
  Treating any failed build as success has the opposite problem: unrelated failures can make the suite look green.
- **Reuse examples or widen visibility for tests.** Examples should illustrate a design without becoming fixtures.
  Adjusting the boundary under test can hide precisely the regression the test should expose.
- **A feature per prerequisite, silent skips or a mandatory process-per-test runner.** The first two obscure coverage;
  the last defeats sharing compilation across cases.

## Consequences

Fast tests support local changes but cannot establish erasure or full target compatibility. Full verification costs more
disk and requires the selected toolchains and tools. A failure of the test environment is visible rather than
indistinguishable from a verified claim.
