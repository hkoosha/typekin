# ADR 0040: Typekin type overhead is relative to an equivalent primitive operation

- Status: Accepted

## Context

A transparent representation establishes layout, not execution cost. A constructor may disappear completely after
inlining while leaving a validation branch behind. Whether that branch is overhead depends on the contract of the
operation.

## Decision

### What would the caller otherwise have written?

For two unsigned percentages bounded by 100, a nonzero divisor can only reduce the dividend. A handwritten division
still has to handle zero, but it does not need to test whether the quotient exceeds 100. Addition is different: 60 and
50 are valid inputs and their sum is not a valid percentage. Comparing both operators with unchecked primitive
arithmetic would penalize a required check in one case. Copying all the type's checks into the reference would hide a
redundant one in the other (ADR 0005).

An erasure claim concerns the optimized machine code for a specific operation compared with a handwritten primitive
implementation under the same conditions. The reference performs the work required by the contract, not necessarily the
work expressed in the expansion. A proven conversion has a bare conversion as its reference. A fallible conversion whose
inputs may be out of range has a reference that checks the range.

The distinction also applies to what the compiler may assume. A representation that excludes a bit pattern can make a
check redundant. A comparison that depends on this fact does not establish the same result for storage without that
guarantee (ADR 0011, ADR 0012).

### What an instruction comparison can establish

Even when the two calculations are equivalent, the compiler has choices. In one x86 comparison it exchanged the operands
of a comparison and changed the condition code accordingly. The output was no longer byte-identical, but the reversal
alone did not demonstrate extra work. Discarding all instruction differences in favor of a count would have the opposite
weakness: a call and a register move would each count as one.

Matching instructions, apart from incidental differences such as addresses, are evidence of erasure. A weaker comparison
supports only a weaker claim. For example, a packed constructor that takes an aggregate can schedule work differently
from one taking separate arguments. Equal instruction counts alone imply neither identical code nor equal latency.

## Evidence

### Can the comparison detect an extra layer?

Unoptimized builds provide a useful negative control because much of the typekin machinery is still present. They are
not an oracle for every individual pair. In the float-domain comparison, forced inlining made six of nine pairs
identical even without optimization. The remaining differences showed that the comparison could still distinguish the
implementations across that collection.

### Can another comparison change the answer?

Compiling many probes together amortizes the cost of starting the compiler and building dependencies. It also lets the
optimizer see other functions. A sequence repeated often enough may be factored out into a shared function, making the
apparent cost of one type depend on unrelated neighbors. Disabling that optimization would change the program being
measured.

The batched and isolated builds compared by `xscript/asm/asm_layout.py` covered 544 probes, four targets and six
optimization levels. Of 13,056 comparisons, 139 differed, all of them through outlining on AArch64 at `z`. That
combination calls for isolation; elsewhere batching changed no probe. This holds only while the probes share no callee
that LLVM inlines or specializes according to its other callers. Such a callee ties a probe to its neighbors without any
outlining, and can make a handwritten reference longer than it is in isolation. The general erasure claim excludes `z`
because the savings from sharing instructions across functions depend on the surrounding program.

## Rejected alternatives

- **Inline annotations, elapsed time or binary size as proof.** None shows whether one particular call retains extra
  work. An aggregate size reduction can coexist with a more expensive operation.
- **Universal batching or universal isolation.** Unrelated functions can change optimizer decisions, but separate
  compilation adds no evidence where the comparison is independent of its neighbors.
- **Disabled optimization passes or ignored calls to outlined functions.** Both can hide differences that occur in a
  consumer's build.
- **A guarantee for every size optimization, or no evidence for size optimization.** Both conflate ordinary local
  overhead with code sharing across functions.

## Consequences

The result is specific to the reference, compiler, target and build settings. A difference can expose additional typekin
work, a mismatch in the reference or a change in how the compiler treats equivalent code. The comparison alone does not
identify which one occurred.
