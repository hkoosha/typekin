# ADR 0002: The numeric domain language

- Status: Accepted

## Context

A numeric wrapper needs a membership test for incoming values. Typekin also needs to reason about that same set without
running user code. If validation and analysis disagree even about zero, a valid input can break the precondition of
`NonZero` storage.

## Decision

Write `domain` as a set of primitive values, not a predicate with an implicit variable:

```rust
#[typekin::integral(domain = (1..12 | 87..) & !{10} & !mul(3))]
struct Code(u8);
```

Use Rust ranges, explicit sets such as `{5, 9}`, multiples, predicates and tests on a function's result. For example,
`rem_euclid(16) in {3}` selects one residue class. `|` means union, `&` intersection and `!` complement within the
operand type. Intersection binds more tightly than union. Require grouping where the scope of a function test is
ambiguous: `abs in (..5 | {9})` and `(abs in ..5) | {9}` differ on `-9`. Write `abs !in ..5` to negate the test.

Resolve constants against the operand they constrain. In particular, `abs` on a signed integer yields its unsigned
magnitude, even at the signed minimum. Use literals and qualified primitive constants, not arbitrary Rust expressions.
Reject bounds that fit no supported width (ADR 0003). Function arguments must fit at every width; integer divisors must
be at least two. Float membership follows ADR 0004.

Admit only functions for which membership is pure and defined on the whole input type. For unsigned `ilog2`, interpret
each result `k` as the input range `2^k..2^(k+1)`. Thus `ilog2 in 3..=5` means `8..=63`. Zero belongs to no such range
and does belong to its complement. This needs no logarithm at run time.

Use one resolved meaning for validation, exact zero membership, storage and proofs. Normalize without adding
comparisons: merge and intersect ranges on the same operand, discard redundant bounds and absorb excluded endpoints. For
example, `0.. & !{0}` needs just `> 0`. Reject a domain proven empty or universal across all widths. Check the
applicable set before running `valid` callbacks in declaration order (ADR 0006).

## Rejected alternatives

- Lists of ranges and `+` for union cannot express intersections and exclusions directly. Comparisons without a left
  operand and `%3` for divisibility invite opposite readings. Set builders add a variable without adding power.
- Arithmetic or `-` for difference makes `1..10 - 2` ambiguous. User constants and arbitrary calls also hide values,
  overflow or side effects from expansion. Use `valid` for user code.
- Probing zero before typing can miss a function's effect. For example, `abs_diff(5) in !mul(3)` admits zero.
- Splitting every exclusion into two ranges can double the instructions. Reversing a float comparison to express its
  complement also changes the answer for NaN.

## Consequences

The language trades some brevity for predictable checks. A callback can narrow membership beyond what it can express,
but a proof cannot assume facts about the callback's result without establishing them separately.
