---
okf_version: "0.3"
title: typekin knowledge
description: Find the source of a generated Rust API, the rules for changing it, and the checks that exercise it.
---
# typekin knowledge

The [upstream OKF specification](https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md) defines the bundle format only. The [agent contract](governance/agents.md), [policies](governance/index.md) and [domain contracts](domains/index.md) are typekin's repository rules. Use the accepted decisions in `adr/` and the project sources as evidence; the records in `adr/rejected/` are not rules. Never silently bypass a decision to resolve a discrepancy.

## Start a task

- [Personas](personas/index.md) — use the maintainer role.
- [Governance](governance/index.md) — read the agent contract and the policies that apply.
- [Domains](domains/index.md) — choose the applicable family and shared contracts. The [workspace map](domains/project.md) identifies crates; the [macro source map](domains/sources.md) identifies individual generators and tests.
- [Recipes](recipes/index.md) — choose the narrowest workflow.
- [Skill composition](composability.md) — select just the procedures the task needs.
- [Skill descriptions](skills/index.md) — match the selected concepts to native skills.
- [Command catalog](commands.md) — choose checks and identify commands that rewrite files.

## Maintain the bundle

- [Knowledge maintenance](maintenance.md) — update sources, links and review evidence.
