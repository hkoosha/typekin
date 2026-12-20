---
name: clean-cutover
description: "audit a named migration for leftovers only when the user explicitly invokes clean-cutover."
metadata:
  category: development
  owner: maintainers
  evidence: .agents/okf/governance/agents.md
---
# Clean cutover audit

Use this procedure to audit a named migration for leftovers only when the user explicitly invokes clean-cutover.

## Procedure

1. Stay within the named scope. This audit neither authorizes a breaking change nor gates typekin’s ordinary pre-1.0 replacement rule.
2. Trace replaced syntax or items through parser tables, emission, re-exports, callers, fixtures and examples. Distinguish current explanations from records of past decisions.
3. Report leftover aliases, parallel paths or migration-specific diagnostics. Only change code when requested; preserve the README, ADR and expansion boundaries.

## Verify

Account for every affected consumer and identify obsolete paths or stale generated output. For requested edits run the relevant consumer checks.

See [project policy](../../okf/governance/agents.md) and the [command catalog](../../okf/commands.md).
