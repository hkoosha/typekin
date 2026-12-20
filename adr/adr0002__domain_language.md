# ADR 0002: The numeric domain language

- Status: Accepted

## Context

`abs_diff(5) in !mul(3)` admits zero: its distance from five is not a multiple of three. A storage decision based on the
set to the right of `in` alone would exclude zero and could put an accepted value into `NonZero` storage. The same
question about membership arises in validation, storage selection and proofs.

## Decision

### A set has a meaning before there is code to test it

A Rust predicate would suffice for a constructor. It would not answer the question the macro has to settle before the
constructor exists: is zero a possible stored value? Running arbitrary user code at expansion is not an option, and
recognizing a few familiar spellings would give equivalent predicates different storage guarantees. Typekin therefore
separates a set it can reason about, `domain`, from code it can only call, `valid`.

The set is relative to the type of the value. In `abs_diff(5) in !mul(3)`, the set on the right describes **distances**.
Zero is not in that set, but the input zero has distance five and so passes the test. This is why a function test
describes the inputs whose results are members of a second, typed set. The same interpretation answers the storage
question and determines what the constructor tests.

### Grouping and exceptional inputs

Union, intersection and complement combine sets. Intersection binds more tightly than union, but precedence alone cannot
tell whether a union extends a function's result set or combines two tests on the input. For example,
`abs in (..5 | {9})` admits `-9`; `(abs in ..5) | {9}` does not. Requiring parentheses in this case puts the distinction
where the two meanings diverge.

Complement also requires a yes or no answer for **every** input. Signed `abs` therefore denotes unsigned magnitude even
at the signed minimum. Unsigned `ilog2 in 3..=5` denotes `8..=63`. Zero fails that test and belongs to its complement;
neither test needs to evaluate a logarithm at zero. Qualified primitive constants and functions with defined membership
rules keep such deductions possible without evaluating user code.

A `valid` callback runs after the set test, in declaration order. It may rely on the bounds established so far. Since it
can only reject more inputs, a set that excludes zero still justifies nonzero storage. The reverse inference is
unavailable: a callback can reject zero without giving the macro evidence of that fact.

## Rejected alternatives

- **Range lists joined by `+`.** Lists express unions but not intersections and exclusions directly.
- **Implicit comparisons, `%3` and set builders.** Bare operators leave the operand or the test implicit. A bound
  variable makes it explicit but adds a name to expressions about a single value.
- **Arithmetic, set difference spelled `-`, and unrestricted Rust expressions.** `1..10 - 2` has two readings. User
  constants and calls can hide values, overflow or side effects from the analysis.
- **Zero membership before typing.** The distance example depends on the function and its operand type.
- **Expansion of exclusions into ranges or reversed comparisons.** Splitting a range can double the comparisons;
  reversing a float comparison loses NaN from the complement (ADR 0004).

## Consequences

The same set can justify a storage choice and a shorter test, such as `> 0` for `0.. & !{0}`. An explicit domain known
to admit every value or none across all widths is rejected. A proof that needs more than the set guarantees requires
separate evidence about the callbacks.
