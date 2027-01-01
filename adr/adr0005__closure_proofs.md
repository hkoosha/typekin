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

### Domains with the author's own functions

A function of the author's can reject a result anywhere inside a range, and its body is opaque to the macro. No argument
about intervals applies to it. But the compiler can run it. Where there are few values, it can run the validation on
each of them and then try the operation on every permitted pair. Trying everything is a proof: no pair is left over that
could give an invalid result.

The macro already knows where this is needed. A function in `domain` has a path, so the set and the functions are told
apart without the author's help, and the declaration says everything there is to say. The proof is therefore automatic,
like the symbolic one. `without = proven` turns both off.

**The answer is a constant, not an assertion.** An automatic proof is asked about every operation of the type, and most
types have operations that are not closed: even numbers add up to even numbers, but half of `6` is `3`. An assertion
would reject that type for an operation that merely needs its check. So the generated code asks whether the operation is
closed and takes one of two paths: without a check, or with the ordinary one. The optimizer removes the other path. A
declaration never stops compiling because the answer is no.

**At most 256 values are tried.** An eight-bit type has 256 bit patterns. A wider type qualifies when its domain without
the functions admits at most 256 values: the functions only narrow that set, so validating its members finds every valid
value. That limits the work to 65536 pairs. Two 16-bit operands would already admit `2^32`. A right-hand side that may
be any value of the primitive can be tried on eight-bit types only.

**Only what a program uses is evaluated.** The compiler evaluates an ordinary constant in every build, whether or not
anything reads it. For 20 types with six operations each, that took 3.4 seconds even with a fast loop. A constant inside
a generic function is evaluated only for the instances that a program contains. The questions and the table of valid
values are therefore such constants. `cargo check` evaluates none of them.

## Evidence

An interval alone cannot establish that the sum of two multiples of four remains a multiple of four. The residue
survives even unsigned wraparound because the modulus of the primitive is divisible by four. In an x86-64 comparison,
addition of such `u32` values took two instructions with the proof, the same as raw addition, and ten with validation.

The [soundness arguments](../.agents/okf/domains/closure.md#soundness-arguments) distinguish result bounds (E1–E8),
exact inclusion and arithmetic safety (E9–E15, including the no-overflow argument E13), congruences and known bits
(E16–E27), and exhaustive validation (E28–E29).

In a scratch crate with 20 types over `u8`, each with 128 valid values, the questions of unused operations cost nothing
beyond the larger expansion: `cargo build` took 0.36 seconds, against 0.25 without proofs, and `cargo check` 0.34
against 0.23. Each used operation added about 15 milliseconds. Seven operations over 256 values of a `u64` took 1.7
seconds together, because wide types need wider arithmetic.

## Rejected alternatives

- **Unconditional validation.** This leaves checks that an optimizer cannot always remove. An assumption about the
  operands alone does not establish that their result is valid either.
- **Only small integers or a fixed number of intervals.** A large domain may admit a simple argument. The cost of
  reasoning about combinations of operands is a better limit than the cardinality of the domain.
- **Enumeration without a limit.** Two 16-bit operands already admit `2^32` pairs. Sampling those pairs cannot prove a
  universal claim.
- **Enumeration bounded by the width of the primitive.** A wide type whose domain admits few values has as few pairs
  to try as a byte. The number of values tried, not the width that holds them, decides whether enumeration is feasible.
- **Enumeration in place of the symbolic analysis.** For a domain without functions the macro finds the answer at any
  width, and no build pays for it again.
- **Ordinary constants for the answers.** Every build would evaluate all of them, used or not.
- **The same arithmetic analysis for floats.** Rounding, signed zero and NaN invalidate integer arguments (ADR 0004).

## Consequences

An inconclusive analysis leaves validation in place, so a declaration never stops compiling because a proof fails.
Nothing in the declaration says which checks remain. The generated documentation marks the operations that the macro
proved. For a domain with functions it cannot: the answer is known only after the documentation is written.

The author's function runs while the program is compiled, on every value that the rest of the domain admits. One that
panics for such a value stops the build, and a slow one makes it slow. The type can then do without proofs, except that
an eight-bit type still runs its function to publish its valid values (ADR 0026).
