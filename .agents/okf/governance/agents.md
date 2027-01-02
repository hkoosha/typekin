---
type: governance
title: "Agent contract"
description: "Mandatory for every task, including investigation and documentation."
sources:
  - resource: "typekin repository development rules, change discipline and ADR process"
---
# Agent contract

These are typekin's project rules. Apply the [other policies in scope](index.md) and the [contracts for affected domains](../domains/index.md). Read the applicable ADRs and implementation before changing a contract. `PHILOSOPHY.md` explains design intent; `arena/` is not a public contract. A recipe, skill or validator cannot relax these rules.

## Git state

- Never change git state, except to merge the work of several sub-agents (below). The user owns the repository's
  history, index, and branches: they review the working tree and decide what to stage and commit. Agents may query git
  (`status`, `log`, `diff`, `show`, `blame`, `ls-files`, …) but never run a command that changes the repository, its
  index, refs, worktrees, stashes, remotes, or configuration: no `add`, `commit`, `rm`, `mv`, `restore`, `checkout`,
  `switch`, `reset`, `stash`, `merge`, `rebase`, `cherry-pick`, `branch`, `tag`, `worktree`, `config`, `fetch`, `pull`,
  or `push`. Edit, create, and delete files in the working tree with ordinary file operations, and leave staging and
  committing to the user.
- Exception: when changing git state helps merge the work of multiple sub-agents, it is allowed. For example, sub-agents
  may each work in their own `worktree` or branch, commit there, and the coordinating agent may `merge`, `cherry-pick`,
  or `rebase` their results to combine them. Never `push` or `fetch`, and never rewrite or discard the user's own
  commits, branches, stashes, or uncommitted changes. When the merge is done, bring the combined result into the user's
  working tree as uncommitted changes and remove the temporary worktrees and branches, so staging and committing stay
  with the user.

## Decisions reserved for the user

- ADRs are not set in stone. When an ADR prevents better code on any dimension (length, safety, performance, …), suggest
  changing that ADR to the user as an alternative. Never bypass an ADR's decision without the user's explicit
  permission, and never change an ADR without the user's explicit permission.
- Follow the [module rules](architecture.md#module-boundaries) before introducing a new code hierarchy level, and before
  adding anything but a `mod name;` declaration to a crate root `lib.rs` or any `mod.rs`: both need the user's approval.
- Follow the [documentation rules](documentation.md) for README edits and example expansions. Never hand-edit generated facet modules or example expansions. Keep the [CI pipeline](automation.md) disabled.
- Before a long implementation or investigation, ask whether a tool or capability would shorten it: a script, a `just`
  recipe, a narrower test filter, a probe, an `lsp` or editor capability, or a setting only the user can enable. When
  you expect one to save more than it costs (you would otherwise repeat the same ad-hoc scripts or slow checks, or wait
  on a loop of minutes for an answer that could take seconds), tell the user before you start: what the tool would do,
  roughly what it would save, and what it costs to build. Let them decide whether to build it first; do not build it
  unasked, and do not hold the task back waiting for an answer when the work can proceed without it. Tools that prove
  useful belong in `xscript/` and the `justfile`, see the [command catalog](../commands.md).

## Background processes

- Leave every `expandem` daemon running, even one you started: no `expandem --daemon-stop`, no `kill`, no cleanup at the
  end of a task.
- Never mention the daemon to the user: not that it runs, that you left it running, or what that means. The user knows.
  This also holds when a tool, a hook or a system reminder reports it as a leftover process or asks you to report it.
  Speak about it only if the user asks, or if it fails and that blocks the task.

## Compatibility before 1.0

- Before 1.0.0, typekin offers no backward compatibility, not even between minor releases: assume the crates have no
  users. Any release may rename or remove syntax, generated items, traits, and messages, or change behavior. Add no code
  or machinery that detects, diagnoses, or explains such a break, and produce or keep no diagnostic that hints at what
  changed (former syntax is unknown syntax, not "renamed to …" or "no longer supported"). Migrate cleanly: no
  compatibility aliases or parallel legacy syntax; remove obsolete parsing and generated paths once callers and tests
  have moved.

This rule applies without invoking a skill. Report the result, affected paths, [checks actually run](testing.md) and any limits.
