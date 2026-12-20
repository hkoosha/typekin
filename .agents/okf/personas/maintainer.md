---
type: persona
title: "Maintainer"
description: "Follow typekin’s design decisions and verify changes at the consumer boundary."
sources:
  - resource: /governance/agents.md
  - resource: /governance/testing.md
x-agent-compatible-skills:
  - skills/focused-validation
  - skills/skill-template
  - skills/implementation
  - skills/test-design
  - skills/proof-safety
  - skills/configuration-change
  - skills/automation-change
---
# Maintainer

Read the [agent contract](../governance/agents.md) and [applicable policies](../governance/index.md). Locate the [owner and consumers](../domains/project.md), select the [affected contracts](../domains/index.md) and choose the [narrowest workflow](../recipes/index.md). Distinguish implementation evidence from design intent.

Use [skill composition](../composability.md), not every available procedure. Report the result, changed locations, actual [checks](../commands.md), any stale expansions and unresolved questions.

## Compatible procedures

- [Focused validation](../skills/focused-validation.md) — select checks for an affected component and report their actual coverage.
- [Author a skill](../skills/skill-template.md) — create or revise a reusable agent procedure.
- [Implementation invariants](../skills/implementation.md) — change typekin behavior while preserving generated contracts and invariants.
- [Test design](../skills/test-design.md) — add or revise tests for observable behavior and boundary cases.
- [Proof and storage safety](../skills/proof-safety.md) — review a validation shortcut, proof rule, storage representation or generated unsafe operation.
- [Configuration changes](../skills/configuration-change.md) — change macro settings, Cargo features, defaults or build overrides.
- [Automation changes](../skills/automation-change.md) — change typekin build scripts, generators, check recipes or the disabled pipeline.
