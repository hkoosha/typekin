---
type: governance
title: "Automation"
description: "Build scripts, verification lanes, generators and tooling."
sources:
  - resource: "typekin justfile, xscript and disabled GitLab pipeline"
---
# Automation

## Entrypoints

- `xscript/`: scripts that ADRs rely on, such as `facet_bench.py` (the measurement gate of ADR 0038),
  `macro_cost_bench.py` (expansion size and compile time; gate M of ADR 0041), and `asm_layout.py` (ADR
  0040's batched-against-per-case assembly check), and the lanes `facet_gen.sh`, `msrv.sh` (downstream consumers on
  exactly the `rust-version`, in the default and the inline mode), `compat/mixed.sh` (a graph mixing the three
  modes), and `compat/latest_deps.sh` (the newest compatible dependencies, in a copy).
  `.gitlab-ci.DISABLED_BUT_KEPT_UPDATED.yml` holds a pipeline for these lanes, disabled: keep it
  current, do not enable it.
- `justfile`: check, test, lane, and maintenance recipes. The [catalog](../commands.md#commands-that-rewrite-files)
  distinguishes read-only checks from commands that rewrite sources.

Use manifest package names. Keep the dated baseline deliberate and propagate `TYPEKIN_NIGHTLY` to nested builds.

## Check versus regenerate

Keep [facet freshness and regeneration](../domains/sources.md#facet-generation) separate. Preserve fixture isolation, locked dependencies and [assembly negative controls](assembly.md). See [commands](../commands.md) for effects and [documentation](documentation.md#examples-and-expansions) for example expansions.
