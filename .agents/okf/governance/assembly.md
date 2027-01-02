---
type: governance
title: "Assembly verification"
description: "Erasure evidence, fixture isolation, optimization levels and negative controls."
sources:
  - resource: "typekin macro assembly harness, asm_case probes and ADR 0040"
---
# Assembly verification

- Preserve the optimized assembly comparison for changes that claim facet erasure. The full `e2e` test set includes
  optimized comparisons and unoptimized negative controls; compilation or `#[inline]` alone is not proof.
- Match the reference's signature and required checks to the type's contract. Compare safe output separately
  from output relying on storage assumptions. Cover the stable mode and any distinct nightly paths on
  the affected targets. Strip ambient flags; compare symbols under the same compiler and build settings.

## Batching and isolation

- Assembly fixtures may share one crate per target, opt-level and mode (stable or nightly, and `TYPEKIN_TEST_FLAGS`), one module per case. What they check runs through
  `#[inline(always)]` paths, which other cases in the same crate cannot inline differently: `alwaysinline` ignores
  caller count and cost, so how widely an `#[inline(always)]` helper is shared does not matter, and inline items are
  copied into every codegen unit that uses them, so how the crate is split does not block inlining. Any other callee
  shared across cases can still be inlined or specialized differently batched than alone. Keep such callees out of probes,
  hand-written references included: write a range test as a pattern or as comparisons, not with
  `RangeInclusive::contains`. The one that generated code needs, core's `Option::expect` behind the facet module's `fail`,
  has its address taken in every fixture crate's `main`, so LLVM cannot build a message into it. A difference that changes
  both probes of a raw/wrapped pair alike is reported by `xscript/asm/asm_layout.py` as known, every other one fails.
  LLVM can still merge identical probes of different cases into an alias or a jump, so each case declares its own types
  and gives its probes distinct bodies; merging is not disabled with compiler flags. Panic locations, anonymous
  constants, and local labels are numbered across the whole crate, so the comparison normalizes labels and relocations.
  Effects within one case, such as instruction selection changing below opt-level 2 or the extra `#[inline(always)]`
  layer of checked float conversions, look the same batched or not. The exception is LLVM's machine outliner, on by
  default for AArch64 at opt-level z: it moves instruction sequences repeated anywhere in the crate into shared
  functions, and probes with distinct IR can still compile to the same instructions, so that combination builds one
  crate per case.
- Give LLVM each bound in an `assert_unchecked` of its own. When it uses one that joins two with `&&` can depend on the
  rest of the crate.
- Keep assembly fixtures separate from the compile-pass and rejection fixture crates, and do not change them for
  unrelated work.

## Comparisons and exceptions

Opt-levels 1, 2, 3, and s must match the raw code. At level 0 require a difference in each fixture, not for every
pair: even unoptimized code can inline a trivial wrapper. Add a control for a check that must survive optimization
or a compiler limitation when that distinction matters. Below level 2 checked float
conversions compare against the same check behind one `#[inline(always)]` layer, which changes instruction selection by
itself, and a packed record's `make`, whose values-struct argument schedules the same instructions differently from
plain arguments, compares instruction counts (`assert_not_longer`). Opt-level z has its own `opt_level_z` modules: size
optimizations such as the AArch64 machine outliner move sequences repeated anywhere in a crate, hand-written code
included, into shared functions, which typekin's erasure promise does not cover.

See [toolchains and targets](../commands.md#fixture-crates-and-toolchains) for prerequisites. A [probe](../recipes/inspect-generated.md) informs a decision but does not replace a regression case.
