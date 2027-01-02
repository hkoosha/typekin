# ADR 0002: The numeric domain language

- Status: Accepted

## Context

`abs_diff(5) !in mul(3)` admits zero: its distance from five is not a multiple of three. A storage decision that read it
as `!mul(3)` would exclude zero and could put an accepted value into `NonZero` storage. The same question about
membership arises in validation, storage selection and proofs.

## Decision

### A set has a meaning before there is code to test it

A Rust predicate would suffice for a constructor. It would not answer the question the macro has to settle before the
constructor exists: is zero a possible stored value? Running arbitrary user code at expansion is not an option, and
recognizing a few familiar spellings would give equivalent predicates different storage guarantees. Typekin therefore
separates the set it can reason about from code it can only call. Both are written in `domain`, but never mixed:
`domain = (1..=9 | 20..) & self::is_known(_)` is a set and one function.

The set is relative to the type of the value. In `abs_diff(5) !in mul(3)`, the set on the right describes
**distances**. Zero is a multiple of three, but the input zero has distance five and so passes the test. This is why a
function test describes the inputs whose results are, or are not, members of a second, typed set. The same
interpretation answers the storage question and determines what the constructor tests.

### Grouping and exceptional inputs

Union, intersection and complement combine sets. Intersection binds more tightly than union, but precedence alone cannot
tell whether a union extends a function's result set or combines two tests on the input. For example,
`abs in (..5 | {9})` admits `-9`; `(abs in ..5) | {9}` does not. Requiring parentheses in this case puts the distinction
where the two meanings diverge.

Complement also requires a yes or no answer for **every** input. Signed `abs` therefore denotes unsigned magnitude even
at the signed minimum. Unsigned `ilog2 in 3..=5` denotes `8..=63`. Zero fails that test and belongs to its complement;
neither test needs to evaluate a logarithm at zero. Qualified primitive constants and functions with defined membership
rules keep such deductions possible without evaluating user code.

A value without a result makes the place of a complement matter. `ilog2 !in {3}` is everything outside `ilog2 in {3}`,
so it admits zero. A set with a complement after `in`, such as `ilog2 in (..5 & !{3})`, still describes results, and
zero has none, so it stays out. For every other function the two readings agree. `ilog2 in !{3}` would differ from
`ilog2 !in {3}` in zero alone, which a reader is likely to miss. A complement directly after `in` is therefore
rejected, and the error names the `!in` form. Within parentheses it is needed to cut a hole into a larger set. Whoever
wants all but one result and no zero writes both: `1.. & ilog2 !in {3}`.

### Where the language ends

Some rules have no set the macro can know: a checksum, a table of assigned numbers. The author's own function decides
them. It takes the value and nothing else, `self::is_known(_)`, so the call says all there is to say, and the argument
of a function typekin knows, as in `mul(3)`, stays a constant. The author names it by a path with a `::`. A bare name is
always typekin's, so a function added to the language later cannot capture a name already in use.

A function runs after the set test, and several run in the order written. It may rely on the bounds established so far.
Since it can only reject more inputs, a set that excludes zero still justifies nonzero storage. The reverse inference is
unavailable: a function can reject zero without giving the macro evidence of that fact.

That is also why a function stands only beside the outermost `&`. In `mul(2) | self::is_known(_)` any value might be a
member, and in `!self::is_known(_)` nothing is known about the complement either. The expression would look like a set
and answer none of the questions the set exists for.

## Rejected alternatives

- **A separate `valid = PATH` key.** One rule is then split between two keys, and the domain published for people to
  read (ADR 0023) leaves half of the rule out.
- **Functions anywhere in the set algebra.** Replacing each with "anything" keeps the analysis sound, but a union then
  proves nothing, and the simplifications would have to preserve the order in which functions run.
- **Bare function names.** `is_even(_)` could be typekin's or the author's, and the answer could change with a release.
- **Range lists joined by `+`.** Lists express unions but not intersections and exclusions directly.
- **Implicit comparisons, `%3` and set builders.** Bare operators leave the operand or the test implicit. A bound
  variable makes it explicit but adds a name to expressions about a single value.
- **Arithmetic, set difference spelled `-`, and unrestricted Rust expressions.** `1..10 - 2` has two readings. User
  constants and calls can hide values, overflow or side effects from the analysis.
- **Zero membership before typing.** The distance example depends on the function and its operand type.
- **Expansion of exclusions into ranges or reversed comparisons.** Splitting a range can double the comparisons;
  reversing a float comparison loses NaN from the complement (ADR 0004).
- **A complement directly after `in`, such as `abs in !..3`.** It is a second spelling of `abs !in ..3`, except for a
  function without a result for some input, where the two differ in a value that neither of them shows.

## Consequences

The same set can justify a storage choice and a shorter test, such as `> 0` for `0.. & !{0}`. An explicit domain known
to admit every value or none across all widths is rejected. A proof that needs more than the set guarantees requires
separate evidence about the callbacks.
