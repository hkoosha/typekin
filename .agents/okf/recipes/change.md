---
type: recipe
title: "General change"
description: "Investigate behavior or change tests, documentation or code outside a more specific workflow."
sources:
  - resource: /governance/agents.md
  - resource: /governance/testing.md
x-agent-use-when: "Investigate behavior or change tests, documentation or code outside a more specific workflow."
x-agent-persona: personas/maintainer
x-agent-domains:
  - domains/project
x-agent-skills:
  - skills/focused-validation
x-agent-optional-skills:
  - skills/implementation
  - skills/test-design
  - skills/proof-safety
---
# General change

1. Apply the [agent contract](../governance/agents.md) and [matching policies](../governance/index.md). Identify the source of truth and its consumers. For a question, answer from that evidence; do not treat it as an implementation request.
2. For changes, follow the [existing design](../governance/architecture.md), edit the owner and migrate affected callers. Follow the [documentation and example rules](../governance/documentation.md) and the [test conventions](../governance/testing.md#test-conventions) as applicable. For a generated-code question use [inspection](inspect-generated.md).
3. Choose [validation](../governance/testing.md) for what changed. Walk documentation references or exercise the nearest consumer using the [catalog](../commands.md). Report evidence and gaps.

## Related concepts

- Role: [Maintainer](../personas/maintainer.md).
- Domain: [Project boundaries](../domains/project.md).
- Core: [Focused validation](../skills/focused-validation.md).
- Conditional: [Implementation invariants](../skills/implementation.md), [Test design](../skills/test-design.md), [Proof and storage safety](../skills/proof-safety.md).
