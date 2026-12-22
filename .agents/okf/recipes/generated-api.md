---
type: recipe
title: "Generated API"
description: "Change a macro, its generated behavior, facet traits or domain proofs."
sources:
  - resource: /governance/emission.md
  - resource: /governance/testing.md
x-agent-use-when: "Change a macro, its generated behavior, facet traits or domain proofs."
x-agent-persona: personas/maintainer
x-agent-domains:
  - domains/project
  - domains/sources
x-agent-skills:
  - skills/implementation
  - skills/test-design
  - skills/focused-validation
x-agent-optional-skills:
  - skills/configuration-change
  - skills/proof-safety
---
# Generated API

1. Read the [agent contract](../governance/agents.md), [architecture](../governance/architecture.md) and [emission rules](../governance/emission.md). Identify the declaration and what a consumer must observe. Select the family and shared contracts from [domains](../domains/index.md). For typekin types include [invariants](../domains/backed-types.md) and the affected [expansion modes](../domains/facets.md). For a worked case see [text append validation](../domains/project.md#example-a-forbidden-character-appended-to-a-string).
2. Trace the attribute through parsing, resolution and emission. Include the shared rows, proof engines and facet renderer that consume the same decision. Check [configuration](../governance/configuration.md), [diagnostics](../governance/errors.md) and [proof safety](../governance/proof-safety.md) as applicable.
3. Change the owning code and all affected callers. Cover the behavior at the [right test layer](../governance/testing.md). Coordinate [source examples and documentation](../governance/documentation.md) with the change. Regenerate [facet modules](../domains/sources.md#facet-generation) through `just facet-gen`, never by hand. Respect the separate example expansion gate.
4. Select [checks](../commands.md) for affected modes and callers and smoke-test the relevant example. Report stale expansions and untested modes. Use [expansion comparison](inspect-generated.md) for unchanged output and [assembly verification](../governance/assembly.md) for erasure claims.

## Related concepts

- Role: [Maintainer](../personas/maintainer.md).
- Domains: [Project boundaries](../domains/project.md), [Macro sources](../domains/sources.md).
- Core: [Implementation invariants](../skills/implementation.md), [Test design](../skills/test-design.md), [Focused validation](../skills/focused-validation.md).
- Conditional: [Configuration changes](../skills/configuration-change.md), [Proof and storage safety](../skills/proof-safety.md).
