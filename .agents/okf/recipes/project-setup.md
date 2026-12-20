---
type: recipe
title: "Knowledge maintenance"
description: "Install or update the knowledge tree, routing, policies, skills or command catalog."
sources:
  - resource: /maintenance.md
  - resource: /governance/agents.md
x-agent-use-when: "Install or update the knowledge tree, routing, policies, skills or command catalog."
x-agent-persona: personas/maintainer
x-agent-domains:
  - domains/project
x-agent-skills:
  - skills/focused-validation
x-agent-optional-skills:
  - skills/skill-template
---
# Knowledge maintenance

1. Keep `AGENTS.md` as the host entrypoint. Maintain rules in the [governing policy](../governance/index.md) or [domain contract](../domains/index.md), not a second copy in the entrypoint or a skill. Check the applicable ADRs and repository sources. Replace conflicting or irrelevant imported guidance; do not invent approval gates. Follow [upstream OKF](https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md) for structure and [maintenance](../maintenance.md) for evidence.
2. Trace a real declaration through a workspace member and into a downstream assertion. Confirm inherited settings, features, toolchain, owners, output and a safe check in the source manifests and task definitions. Update [project boundaries](../domains/project.md) and the [catalog](../commands.md) when necessary.
3. Keep indexes, recipe IDs and body links in sync. For skill changes follow `.agents/CONTRIBUTING.md`. Preserve explicit-only activation.
4. Walk a representative route from the [index](../index.md), including the native instructions and the exact check. Check a nonmatching task as well. Run framework validation, the review report and any affected safe example check. Report actual results separately from unverified claims.

## Related concepts

- Role: [Maintainer](../personas/maintainer.md).
- Domain: [Project boundaries](../domains/project.md).
- Core: [Focused validation](../skills/focused-validation.md).
- Conditional: [Author a skill](../skills/skill-template.md).
