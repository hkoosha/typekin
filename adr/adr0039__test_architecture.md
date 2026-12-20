# ADR 0039: Test boundaries for generated code

- Status: Accepted

## Context

Procedural macro output compiles in the consuming crate. Inspecting an expansion alone cannot establish whether it
satisfies privacy rules, excludes a trait, allocates on rejection or supports constant calls. Consumer examples also
cannot establish proof soundness over an entire domain. The test boundary depends on the property under examination.

## Decision

Test each behavior at the least expensive layer that directly observes it. Avoid duplicating cases across layers.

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

Verify compiler compatibility on the minimum version claimed for each stable `konst` milestone. Exercise a constant call
that distinguishes the milestone from its predecessor and verify that earlier capabilities remain available. The
increase applies across typekin and need not affect every wrapper (ADR 0010).

### Attribution of compiler diagnostics

Keep successful and intentionally rejected programs separate. Batch compatible cases to share compilation, but attribute
each diagnostic to its own case using the primary source location. A rejection requires the expected error there and no
unrelated errors. A dependency failure or an error outside the cases invalidates the batch. Negative controls must show
that the harness detects these distinctions.

Isolate fixture builds from caller flags and concurrent writes. Share work within a run without requiring unrelated
builds to share mutable output. Give distinct behaviors independently named tests so a failure identifies the broken
contract rather than a position in a list.

### Fast and full test coverage

The default test run includes environment-dependent checks. The optional fast set omits expensive builds and
instrumentation. A missing prerequisite fails any selected test that depends on it. Test interactions in a common
context: for example, verifying a cross-mode proof requires a producer and a consumer in the same dependency graph (ADR
0041).

## Rejected alternatives

- **Expansion snapshots as the primary contract.** They pin incidental spelling and order without establishing what Rust
  or a downstream caller can do with the expansion.
- **A new crate for every assertion.** It repeats dependency and compiler work even for ordinary type-system checks.
  Accepting any failed build as an expected rejection would allow unrelated errors to satisfy the test.
- **Reuse examples or widen visibility for tests.** Examples should illustrate a design without becoming fixtures.
  Adjusting the boundary under test can hide precisely the regression the test should expose.
- **A feature per prerequisite, silent skips or a mandatory process-per-test runner.** The first two obscure coverage;
  the last defeats sharing compilation across cases.

## Consequences

The fast set does not establish erasure or full target compatibility. Full verification requires additional disk space,
toolchains and tools. Missing prerequisites are reported as failures.
