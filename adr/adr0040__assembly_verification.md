# ADR 0040: Assembly verification of wrapper overhead

- Status: Accepted

## Context

A transparent representation guarantees layout. Inlining can remove method calls while retaining branches or repeated
validation. Measuring wrapper overhead requires a reference implementation that performs the checks required by the same
contract.

## Decision

For each erasure claim, compare two functions with matching interfaces: the generated operation and the most efficient
correct handwritten equivalent on the primitive. Both must satisfy the same contract. Compare a proven conversion with
the bare conversion and an unproven one with code that checks its result. Evaluate optimizations that rely on storage
assumptions separately from those available in safe code alone (ADR 0011, ADR 0012).

### Comparison criteria

Compare emitted instructions by symbol under the same compiler, target and build settings. Normalize incidental
addresses, labels, relocations and padding, not observable work. Require matching optimized code at optimization levels
`1`, `2`, `3` and `s`. Cover the default strategy and exercise distinct inline and nightly paths where dispatch or
optimization can differ (ADR 0041). Use multiple architectures; an optimization on the host is not evidence for a cross
target.

Where equivalent code differs in instruction selection or scheduling, state the narrower criterion for that case and
justify its reference. For example, a packed constructor taking an aggregate can schedule instructions differently from
a function taking individual arguments. An instruction-count comparison establishes only a bound on the number of
instructions. It does not establish byte identity or equal latency.

Measure `z` separately. Size optimization can move repeated instructions into shared functions based on unrelated code
in the same crate. The general erasure guarantee excludes this optimization level.

### Negative controls and isolation

Require a negative control for each fixture. At optimization level `0` the comparison must detect a difference, but not
necessarily for every pair: even unoptimized code can inline a trivial wrapper. Where appropriate, also show that a
check that must survive optimization actually survives. A separate control for a compiler limitation can signal when a
special implementation is no longer justified.

Batch probes only when doing so preserves the comparison. Keep cases distinct, detect cross-case merging and compare
batched with isolated builds. Isolate cases where other functions affect the optimizer. Keep the compiler's normal
optimization passes enabled and exclude ambient build flags from the experiment.

## Evidence

In a float-domain comparison six of nine pairs were identical even without optimization. This makes a blanket
requirement that every unoptimized pair differ an unreliable control. The layout comparison in `xscript/asm_layout.py`
exposes a different hazard: at `z` on AArch64, outlining can change a probe merely because another case is present. That
combination warrants isolation even when the probe bodies are distinct.

## Rejected alternatives

- **Trust successful compilation, inline annotations, elapsed time or total binary size.** None establishes whether an
  individual operation retains extra work.
- **Build every probe separately, or always batch.** Universal isolation repeats expensive compilation. Unconditional
  batching lets merging and outlining confound the comparison.
- **Disable optimizer passes or normalize away calls to outlined functions.** Either changes the experiment to hide
  behavior a consumer can encounter.
- **Ignore size-optimized builds, or promise exact erasure under all size optimizations.** Both obscure the difference
  between ordinary wrapper overhead and whole-program code sharing.

## Consequences

An erasure claim applies to the tested reference, configurations and controls. Assembly comparisons are part of full
verification (ADR 0039). When a comparison changes, determining its cause requires examining the generated code, the
reference and compiler behavior.
