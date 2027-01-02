---
name: fast
description: "never run slow tests without the user's permission; only when the user explicitly activates fast."
metadata:
  category: testing
  owner: maintainers
  evidence: .agents/okf/governance/testing.md
---
# Fast checks only

Use this procedure only when the user explicitly activates fast. It then holds for the rest of the session, until the user turns it off.

## Procedure

1. Never run slow tests without the user's permission: no `just test`, `test-slow`, `test-fixtures`, `test-asm`, `test-miri`, `test-doc` or `nightly` lane, and no direct `cargo` command that runs them. This wins over every recipe, skill and command catalog entry that says to run one, and it holds for subagents too: tell them.
2. Check a change with the unmarked tests that cover it, without features: `just test-fast`, or `cargo +nightly test --locked` with a filter and `--skip slow::`. Prefer the filter.
3. If a change needs a slow test, don't run it. Name the command and say what it would check, and let the user decide. A permission covers only the command it was given for.

## Verify

Before running a test command, confirm that it selects nothing from step 1. In the report, name the slow checks that did not run.

See [testing](../../okf/governance/testing.md#fast-and-slow-tests) for what counts as slow and the [command catalog](../../okf/commands.md) for the commands.
