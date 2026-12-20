---
name: implementation
description: "change typekin behavior while preserving generated contracts and invariants."
metadata:
  category: development
  owner: maintainers
  evidence: .agents/okf/governance/architecture.md
---
# Implementation invariants

Use this procedure to change typekin behavior while preserving generated contracts and invariants.

## Procedure

1. State what a consumer should compile, observe or be unable to do. Read the [affected contracts](../../okf/domains/index.md) and applicable ADR. If the design requires bypassing a decision, propose the change instead.
2. Locate the [owning source](../../okf/domains/sources.md). Follow a sibling operation from input parsing through resolution to emission. Use the [extension points](../../okf/governance/emission.md#typed-names-and-single-owners) rather than adding parallel tables or decisions.
3. Trace construction, ownership and failure paths in every affected mode. Keep validation on value changes unless the invariant is established. Account for private versus visible storage, const callers and `no_std` paths.
4. Update callers, diagnostics, tests and affected source examples together. Follow the [documentation and expansion rules](../../okf/governance/documentation.md).

## Verify

Check the changed contract through the nearest consumer, including rejection where applicable. For a macro change run the relevant example.

See [project policy](../../okf/governance/architecture.md) and the [command catalog](../../okf/commands.md).
