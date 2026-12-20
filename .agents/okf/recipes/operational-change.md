---
type: recipe
title: "Build and configuration"
description: "Change workspace features, build inputs, tooling or verification lanes."
sources:
  - resource: /governance/configuration.md
  - resource: /governance/automation.md
x-agent-use-when: "Change workspace features, build inputs, tooling or verification lanes."
x-agent-persona: personas/maintainer
x-agent-domains:
  - domains/project
x-agent-skills:
  - skills/focused-validation
x-agent-optional-skills:
  - skills/configuration-change
  - skills/automation-change
  - skills/implementation
  - skills/proof-safety
  - skills/test-design
---
# Build and configuration

1. Read the [agent contract](../governance/agents.md). Trace the setting from manifests, `justfile` or `xscript/` to the build and affected consumers. For a macro option that changes generated behavior, start with [generated API](generated-api.md).
2. Apply [configuration](../governance/configuration.md) to defaults and overrides, [automation](../governance/automation.md) to scripts and lanes, and [proof safety](../governance/proof-safety.md) to unsafe-code selection. Distinguish the workspace toolchain from the compiler used for a downstream fixture.
3. Change the owning input. Keep the disabled CI definition and [command catalog](../commands.md) aligned with local checks. Exercise affected combinations locally and report coverage and side effects.

## Related concepts

- Role: [Maintainer](../personas/maintainer.md).
- Domain: [Project boundaries](../domains/project.md).
- Core: [Focused validation](../skills/focused-validation.md).
- Conditional: [Configuration changes](../skills/configuration-change.md), [Automation changes](../skills/automation-change.md), [Implementation invariants](../skills/implementation.md), [Proof and storage safety](../skills/proof-safety.md), [Test design](../skills/test-design.md).
