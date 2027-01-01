---
type: governance
title: "Automation"
description: "Build scripts, verification lanes, generators and tooling."
sources:
  - resource: "typekin justfile, xscript and disabled GitLab pipeline"
---
# Automation

## Entrypoints

- `xscript/`: scripts by purpose. `benchmarks/` holds every benchmark, such as `macro_cost_bench.py` (expansion size and
  compile time); `asm/` compares assembly, such as `asm_layout.py` (ADR 0040's batched-against-per-case check);
  `snippets/` expands or probes a snippet in a scratch crate; `codegen/` holds the generator `facet_gen.sh`; `words/`
  syncs the spelling dictionary. `compat/` holds the lanes `msrv.sh` (downstream consumers on exactly the
  `rust-version`), `mixed.sh` (a graph mixing both modes), and `latest_deps.sh` (the newest compatible dependencies, in
  a copy). The suffix `.OUTDATED` marks a script that no longer works as it describes.
  `.gitlab-ci.DISABLED_BUT_KEPT_UPDATED.yml` holds a pipeline for these lanes, disabled: keep it
  current, do not enable it.
- `justfile`: check, test, lane, and maintenance recipes. The [catalog](../commands.md#commands-that-rewrite-files)
  distinguishes read-only checks from commands that rewrite sources.

Use manifest package names. Keep the dated baseline deliberate and propagate `TYPEKIN_NIGHTLY` to nested builds.

## Check versus regenerate

Keep [facet freshness and regeneration](../domains/sources.md#facet-generation) separate. Preserve fixture isolation, locked dependencies and [assembly negative controls](assembly.md). See [commands](../commands.md) for effects and [documentation](documentation.md#examples-and-expansions) for example expansions.
