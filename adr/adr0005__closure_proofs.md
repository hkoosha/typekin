# ADR 0005: Closure proofs for integer operations

- Status: Accepted

## Context

For `Percent(u8)` with `domain = ..=100`, dividing two valid values cannot produce a value above 100. Division by zero
can still fail. Addition, in contrast, can succeed arithmetically and produce `101`. Treating these two kinds of failure
as one either leaves redundant checks or removes necessary ones. A false proof can violate the preconditions of
unchecked arithmetic or storage (ADR 0011).

## Decision

Typekin treats closure and arithmetic safety as independent properties. Closure means that for every permitted operand
pair, **if** the operation produces a value, that value satisfies the type's validation. Closure justifies omitting
result validation. Only a separate argument that arithmetic cannot fail justifies omitting an arithmetic check.

For `Percent / Percent`, every nonzero divisor is at least one, so the quotient cannot exceed the dividend. That
argument disposes of a comparison with 100, not the test for a zero divisor. The distinction matters in practice:
optimized division retained a comparison of the quotient with 101 even though the domain rules out that result.

The opposite mistake is possible too. On a byte restricted to multiples of four, `252 + 8` wraps to `4`. The result is
valid precisely because the wrap subtracts 256, itself a multiple of four. Treating closure as evidence that the sum
fits would make this a justification for unchecked addition in the very case where its precondition fails (ADR 0011).

### Which domain a proof covers

The argument about addition relies on **both** operands being multiples of four. A raw byte friend can supply `1`
instead of `8`. Sharing the arithmetic with that friend does not extend the proof to it. The permitted operands,
overflow behavior and pointer width are all part of the claim.

A proof over the type's domain is enough to omit the check. Optional proofs change neither the operation's signature nor
the reporting policy of `checked` (ADR 0008).

### What counts as a proof

The cost of symbolic reasoning depends less on the size of an integer than on the number of cases. Division of two
positive intervals has simple bounds even for 128-bit values. By contrast, if each operand can occupy ten disjoint
intervals, there are a hundred pairs to consider. A bound on combinations therefore admits inexpensive reasoning about
wide types without letting a collection of holes dominate compilation.

When the cases exceed that bound, a proof can still succeed for a larger set of operands. Filling a hole in the inputs
asks a harder question: success covers the original inputs too. Filling the same hole in the acceptable **results**
would make the question easier and could hide an invalid result. This asymmetry lets the analysis trade precision for
work without trading away soundness. A failed bound is not itself a counterexample.

A callback can reject a result anywhere inside a range. Where there are at most 256 values to try, constant evaluation
can instead run the validation on each of them and examine every permitted operation. An eight-bit type has 256 bit
patterns. A wider type qualifies when its domain without the callbacks admits at most 256 values: the callbacks only
narrow that set, so validating its members finds every valid value. A right-hand side that may be any value of the
primitive stays enumerable on eight-bit types only. Such a proof runs in the consumer's compiler, where a failed
assertion rejects the declaration rather than simply leaving a validation in place. That is why enumeration is reserved
for an explicit proof request.

## Evidence

An interval alone cannot establish that the sum of two multiples of four remains a multiple of four. The residue
survives even unsigned wraparound because the modulus of the primitive is divisible by four. In an x86-64 comparison,
addition of such `u32` values took two instructions with the proof, the same as raw addition, and ten with validation.

The [soundness arguments](../.agents/okf/domains/closure.md#soundness-arguments) distinguish result bounds (E1–E8),
exact inclusion and arithmetic safety (E9–E15, including the no-overflow argument E13), congruences and known bits
(E16–E27), and exhaustive validation (E28–E29).

## Rejected alternatives

- **Unconditional validation.** This leaves checks that an optimizer cannot always remove. An assumption about the
  operands alone does not establish that their result is valid either.
- **Only small integers or a fixed number of intervals.** A large domain may admit a simple argument. The cost of
  reasoning about combinations of operands is a better limit than the cardinality of the domain.
- **Enumeration by default.** Two 16-bit operands already admit `2^32` pairs. Sampling those pairs cannot prove a
  universal claim.
- **Enumeration bounded by the width of the primitive.** A wide type whose domain admits few values has as few pairs
  to try as a byte. The number of values tried, not the width that holds them, decides whether enumeration is feasible.
- **A proof engine per declaration or only for facet users.** The cost or availability of an exhaustive proof would
  depend on the expansion mode (ADR 0041).
- **The same arithmetic analysis for floats.** Rounding, signed zero and NaN invalidate integer arguments (ADR 0004).

## Consequences

An inconclusive analysis leaves validation in place. With an explicit `prove` request it is a compile-time error: the
request requires evidence, not permission to omit a check. A possible result outside the domain is not a counterexample
unless some permitted operands actually produce it.
