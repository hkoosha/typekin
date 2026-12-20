---
name: configuration-change
description: "change macro settings, Cargo features, defaults or build overrides."
metadata:
  category: development
  owner: maintainers
  evidence: .agents/okf/governance/configuration.md
---
# Configuration changes

Use this procedure to change macro settings, Cargo features, defaults or build overrides.

## Procedure

1. Identify the configuration owner and the sites that can actually use this option. Read the package manifest, flag or key table and the relevant resolution step.
2. Distinguish absence, explicit choices and later overrides. Preserve the separation of declaration modes, toolchain requirements and Cargo feature availability.
3. Update the defining row and resolution code, targeted diagnostics, affected examples and consumer assertions. Check a neighboring configuration that must not change.

## Verify

Observe the effective API for default and explicit inputs. Verify rejected combinations at the layer that emits the error.

See [project policy](../../okf/governance/configuration.md) and the [command catalog](../../okf/commands.md).
