# Skill descriptions

Use the [composition guide](../composability.md) to select procedures.

- [Focused validation](focused-validation.md) — select checks for an affected component and report their actual coverage.
- [Author a skill](skill-template.md) — create or revise a reusable agent procedure.
- [Implementation invariants](implementation.md) — change typekin behavior while preserving generated contracts and invariants.
- [Test design](test-design.md) — add or revise tests for observable behavior and boundary cases.
- [Proof and storage safety](proof-safety.md) — review a validation shortcut, proof rule, storage representation or generated unsafe operation.
- [Configuration changes](configuration-change.md) — change macro settings, Cargo features, defaults or build overrides.
- [Automation changes](automation-change.md) — change typekin build scripts, generators, check recipes or the disabled pipeline.

## Explicit only

- [Clean cutover audit](clean-cutover.md) — audit a named migration for leftovers only when the user explicitly invokes clean-cutover.
- [Fast checks only](fast.md) — never run slow tests without the user's permission; only when the user explicitly activates fast.
