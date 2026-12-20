# Maintaining typekin's agent guidance

Start with the repository's `AGENTS.md` and the [knowledge index](okf/index.md). The [OKF specification](https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md) governs structure, not project policy. Keep the entrypoint short. Put project rules in [governance](okf/governance/index.md), API contracts and source ownership in [domains](okf/domains/index.md), workflows in [recipes](okf/recipes/index.md), and commands in the [catalog](okf/commands.md). Link to the owner rather than maintaining another copy. Use the [setup recipe](okf/recipes/project-setup.md) when these change.

The bundle root is `okf/`, not the hidden `.agents/` directory. Within it, link to other pages with relative Markdown links. Describe repository evidence in `sources` and put repository paths in code spans. Follow [maintenance](okf/maintenance.md) for metadata. Keep child indexes and logs free of frontmatter.

## Local routing conventions

- Register new pages in their directory index. Use the case-sensitive path from the bundle root minus `.md` as the concept ID.
- For recipes, follow [general change](okf/recipes/change.md). Mirror `x-agent-persona`, `x-agent-domains`, `x-agent-skills` and `x-agent-optional-skills` with body links and set `x-agent-use-when`.
- Follow the [native template](skills/skill-template/SKILL.md). Pair `skills/<name>/SKILL.md` with `okf/skills/<name>.md` using identical descriptions. Add the concept to the [skill index](okf/skills/index.md) and [composition](okf/composability.md). Register `task` skills on the [maintainer](okf/personas/maintainer.md) and matching recipes. Keep `explicit` skills out of both.

From `.agents/`, run `./skillator.sh` and `./skillator.sh review`. The launcher builds an ignored, machine-local executable; distribute the script, not the binary. Navigation and skill agreement are local lint rules, not OKF requirements. Walk a matching and a nonmatching task as well: the checks cannot establish that a policy agrees with typekin. See the [catalog](okf/commands.md).
