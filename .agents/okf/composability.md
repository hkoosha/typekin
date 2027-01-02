---
type: guidance
title: "Skill composition"
description: "Select native procedures for the task without preloading the whole tree."
sources:
  - resource: "typekin AGENTS.md routing instructions and local recipe metadata"
---
# Skill composition

Choose the narrowest [recipe](recipes/index.md). Use its `x-agent-skills` and only those `x-agent-optional-skills` whose triggers match. Apply each once for mixed work. The persona's compatible list is not a load list. For each active `skills/<name>` read `.agents/skills/<name>/SKILL.md` in the repository. The [skill concepts](skills/index.md) describe them for standalone readers.

## Task triggers

- [Focused validation](skills/focused-validation.md) — select checks for an affected component and report their actual coverage.
- [Author a skill](skills/skill-template.md) — create or revise a reusable agent procedure.
- [Implementation invariants](skills/implementation.md) — change typekin behavior while preserving generated contracts and invariants.
- [Test design](skills/test-design.md) — add or revise tests for observable behavior and boundary cases.
- [Proof and storage safety](skills/proof-safety.md) — review a validation shortcut, proof rule, storage representation or generated unsafe operation.
- [Configuration changes](skills/configuration-change.md) — change macro settings, Cargo features, defaults or build overrides.
- [Automation changes](skills/automation-change.md) — change typekin build scripts, generators, check recipes or the disabled pipeline.

## Explicit only

Never infer [clean cutover](skills/clean-cutover.md) from a breaking change. Invoke the audit only at the user's express request. The repository's [pre-1.0 rule](governance/agents.md) always applies.

Never infer [fast](skills/fast.md) from a small change or a hurry. Once the user activates it, it holds for the rest of the session and wins over every step that says to run a slow test.

## Examples

For a text edit bug, use implementation, test design and focused validation. Add proof safety if changing when validation may be skipped. For a command catalog correction, use focused validation alone; describing a command is not changing automation.
