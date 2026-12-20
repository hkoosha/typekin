# Governance

Read the agent contract on every task. Apply all policies in scope, including when a recipe does not name them. Use the [domain index](../domains/index.md) for the detailed behavior of a particular macro or shared mechanism.

## Repository work

- [Agent contract](agents.md) — Mandatory for every task, including investigation and documentation.
- [Documentation and change discipline](documentation.md) — Public documentation, examples, generated output and ADR evidence.
- [Automation](automation.md) — Build scripts, verification lanes, generators and tooling.

## Implementation

- [Architecture](architecture.md) — Workspace structure, module boundaries, shared machinery and Rust style.
- [Macro emission](emission.md) — Typed names, extension points, generated item order, attributes, hygiene and cost.
- [Configuration](configuration.md) — Accepted keys, item attributes, flag resolution and unsafe-code precedence.
- [Errors and diagnostics](errors.md) — Failure channels, generated messages and error payloads.
- [Proof and storage safety](proof-safety.md) — Trust boundaries, permitted unsafe forms, deny behavior and evidence.

## Verification

- [Validation](testing.md) — Select a test layer, organize fixtures and write behavior-focused assertions.
- [Assembly verification](assembly.md) — Erasure evidence, fixture isolation, optimization levels and negative controls.
