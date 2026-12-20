---
name: automation-change
description: "change typekin build scripts, generators, check recipes or the disabled pipeline."
metadata:
  category: tooling
  owner: maintainers
  evidence: .agents/okf/governance/automation.md
---
# Automation changes

Use this procedure to change typekin build scripts, generators, check recipes or the disabled pipeline.

## Procedure

1. Trace the command from the root recipe into its script and nested Cargo commands. Identify toolchain selection, targets, features, lockfiles, outputs and cleanup.
2. Keep checks read-only with respect to tracked files. Keep regeneration separate, preserve failures and propagate toolchains to fixtures. Do not enable CI.
3. Update dependent recipes, the disabled pipeline and catalog when their inputs change. Respect the confirmation gate for example regeneration.

## Verify

Exercise the affected local command on focused inputs. Distinguish syntax checks from executed lanes and report any files rewritten.

See [project policy](../../okf/governance/automation.md) and the [command catalog](../../okf/commands.md).
