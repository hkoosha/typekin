# ADR 0040: Verify zero-cost claims against machine code

- Status: Accepted

## Context

A transparent representation guarantees layout, not the elimination of a call, branch or repeated validation. A compiler
can inline an entire chain of methods and still produce worse code. Conversely, a check required by the wrapper's
contract is not overhead introduced by the abstraction.

## Decision

For each erasure claim, compare a pair of functions with matching interfaces: the generated operation and the best
correct handwritten equivalent on the primitive. Both must implement the same contract. Compare a proven conversion with
the bare conversion, for example, but an unproven one with code that checks its result. Test storage assumptions
separately from what safe code alone can achieve (ADR 0011, ADR 0012).

### Define the comparison before drawing the conclusion

Compare emitted instructions by symbol under the same compiler, target and build settings. Normalize incidental
addresses, labels, relocations and padding, not observable work. Require matching optimized code at optimization levels
`1`, `2`, `3` and `s`. Cover the default strategy and exercise distinct inline and nightly paths where dispatch or
optimization can differ (ADR 0041). Use multiple architectures; an optimization on the host is not evidence for a cross
target.

Where equivalent code differs in instruction selection or scheduling, state a narrower claim for that case and justify
its reference. A packed constructor taking an aggregate can schedule instructions differently from a function taking
individual arguments. A *no more instructions* comparison establishes a size bound in instructions, not byte identity or
equal latency. Do not silently relax the general criterion.

Measure `z` separately. Aggressive size optimization can move repeated instructions into shared functions based on
unrelated code in the same crate. Such results are useful evidence but lie outside the general erasure guarantee.

### Make false positives visible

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

An erasure claim is bounded by its reference, configurations and controls. The full verification set carries this
evidence (ADR 0039). A changed comparison calls for examining the generated code, the reference and the compiler's
behavior, not assuming that a different instruction sequence is either a regression or harmless.
