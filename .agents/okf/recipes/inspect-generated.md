---
type: recipe
title: Generated code inspection
description: Inspect an expansion, compare output or probe code generation without changing the public API.
sources:
  - resource: typekin expansion and assembly probe scripts, justfile and ADR 0040
x-agent-use-when: Inspect an expansion, compare output or probe code generation without changing the public API.
x-agent-persona: personas/maintainer
x-agent-domains:
  - domains/sources
x-agent-skills:
  - skills/focused-validation
x-agent-optional-skills:
  - skills/test-design
---
# Generated code inspection

Start in the workspace root. Locate the [emitter](../domains/sources.md) and the relevant [domain contract](../domains/index.md). Inspection is not permission to [regenerate checked-in expansions](../governance/documentation.md).

## Choose a probe

- Ask the cheapest tool first when investigating generated code or codegen; each answers in seconds:
  - **One declaration's expansion:** rust-analyzer's `expandMacro` on the attribute, through the `lsp` tool:
    `lsp request --file F --query rust-analyzer/expandMacro --payload '{"textDocument":{"uri":"file:///ABS/F"}, "position":{"line":L,"character":C}}'`
    with `L`/`C` 0-based on the attribute's path. It needs the server indexed (the first call can take 30 s; pass
    `--timeout`), and it runs the proc macro as last built, so after editing `typekin-macro` run
    `cargo +nightly check -p typekin-macro` and `lsp reload` before trusting it.
  - **A snippet that is in no file yet:** `just expand-one snippet.rs`, `just expand-one --source '…'`, or `-` for stdin
    (`xscript/expand_one.py`). It compiles the snippet in a scratch crate under `target/typekin-scratch/` that
    depends on the workspace's `typekin` (with `facet_std`; `--serde` adds `serde` and `facet_serde`) under the `e2e` target's
    crate attributes, and prints rustc's full expansion. `--summary` prints, per generated module, each type's inherent
    items (the type's API and handle, the carrier's helpers), the `use super::*` imports left, and every `__` identifier
    with its count, then the call-site items: the quickest check of the naming and hiding rules. The summary reads
    rustc's pretty print with a small lexer; confirm a surprising line in the full output.
  - **Does LLVM fold it?** `just asm-probe snippet.rs` (`xscript/asm_probe.py`) builds a snippet of
    `#[unsafe(no_mangle)] #[inline(never)]` pairs `raw_<name>`/`wrapped_<name>` as objects for the host, AArch64, ARMv7,
    and i686 at opt-levels 1, 2, 3, s, and z (`--targets`, `--levels`) with the assembly fixtures' profile and prints
    instruction counts and whether each pair is equal (`--diff` prints differing listings). It is a probe for deciding,
    not a test: a finding that a decision rests on becomes an `asm_case_*.rs` case (ADR 0040).

## Inspect or compare generated Rust

- Inspect generated code with `expandem` (from the `expandem` crate; `just init` installs it), not `cargo expand`.
  `expandem <file> 'typekin::**'` expands only typekin's macros in that source file and leaves Rust's, serde's, and
  every other macro as written, so the output shows exactly what typekin generates; `--fix` simplifies it for reading,
  as `just expand` does. Items declared inside function bodies stay unexpanded. `expandem` is much slower than rustc:
  where a comparison does not need typekin's expansion isolated, use rustc's
  (`cargo +nightly rustc --locked -p typekin-macro --test e2e -- -Zunpretty=expanded`), which expands every macro, and
  fall back to `expandem` only where that does not serve, such as when other macros' output differs between the two
  sides. To show that a change leaves generated code alone, diff rustc's expansion of the `e2e` target before and after
  (both sides share every other macro, so a difference is typekin's); if it is noisy, diff the `expandem` output of
  every `src/ztests/e2e` file with a typekin attribute instead, in one run per side
  (`expandem --out-dir DIR --file a.rs --file b.rs … 'typekin::**'`): sources sharing a workspace load it once, so one
  run over many files is much faster than one run per file. Differences in trailing commas and spacing don't count. Use
  `cargo expand` only when another macro's expansion matters.

## Report the evidence

Separate expansion differences from codegen findings. For an erasure claim use [assembly verification](../governance/assembly.md). For a fixture failure choose the [matching lane](../commands.md#lanes-and-probes). Report what the selected tool actually observed.

## Related concepts

- Role: [Maintainer](../personas/maintainer.md).
- Domain: [Macro sources](../domains/sources.md).
- Core: [Focused validation](../skills/focused-validation.md).
- Conditional: [Test design](../skills/test-design.md) when turning a finding into a case.
