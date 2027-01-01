---
name: proof-safety
description: "review a validation shortcut, proof rule, storage representation or generated unsafe operation."
metadata:
  category: development
  owner: maintainers
  evidence: .agents/okf/governance/proof-safety.md
---
# Proof and storage safety

Use this procedure to review a validation shortcut, proof rule, storage representation or generated unsafe operation.

## Procedure

1. Write down the property required at the point of use and its source: accepted or published values, exact form, table, visibility, vouching and pointer width. Do not use one as evidence for another.
2. Trace construction and reads through all affected storage and trust paths. Stop a shortcut where the evidence is insufficient; preserve validation, debug assertions and safe alternatives.
3. For a closure rule, maintain its `EVIDENCE` row and differential tests against the reference evaluator. For storage or unsafe emission, check the relevant ADR and the output with and without the `unsafe` overlay.

## Verify

Exercise affected proof sweeps or consumer boundaries; use Miri for unsafe paths and assembly comparisons for erasure claims. Identify which widths and modes actually ran.

See [project policy](../../okf/governance/proof-safety.md) and the [command catalog](../../okf/commands.md).
