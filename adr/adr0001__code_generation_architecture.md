# ADR 0001: One interpretation of a declaration

- Status: Accepted

## Context

A typekin type can accept a value through a constructor, produce it through an operator and tell another type which
values it can hold. Suppose a declaration excludes zero. If the constructor admits zero but the published domain
excludes it, a conversion that relies on that domain can create an invalid value without any error at the call site.

## Decision

FIXME -> I cannot say I'm any wiser reading the following 2 sections. NOTE -> DO NOT REMOVE THE README ABOVE, ONLY
AUTHOR OF IT CAN REMOVE IT.

### Where the meaning of a declaration lives

Consider three questions about a percentage: can a caller construct it from `80`, can its storage rule out zero, and can
another type accept it without validation? It is tempting to answer all three by inspecting the declared range. But a
declaration can also call a function, as in `1..=100 & self::is_step(_)` (ADR 0002). The function may reject `80`, while
the range alone still rules out zero. Another type cannot tell from the range which values the function admits.

The distinction between what the type accepts and what can be deduced about it belongs to one model of the declaration,
shared by every use of those facts. The model is specific to the family: reasoning about a numeric interval requires
knowing the primitive and its width, while reasoning about a string's alphabet does not. What construction and
conversion share across families is the obligation to establish membership, not a way of describing every possible set.

This matters even where the generated functions have nothing in common syntactically. A parser can return an error, a
literal can fail compilation and an operator can panic. All three are capable of introducing a value. If each interprets
the declaration independently, adding a new restriction means finding every place that can create a value, including
ones that make no mention of a constructor. A proof elsewhere can become unsound through a single omission.

### Why one rule need not mean one function

There are two distinct costs to duplication. An inventory of the generator found roughly eleven separate implementations
of the decision to accept or reject a candidate. Consolidating that decision addressed the risk of disagreement. It made
little difference to the size of the generator itself: the code for representing the choices took much of the space that
had gone to repeating them.

The cost in a *consumer* depends on what the rule produces. For a set of 200 integers, repeating the membership test in
each constructor meant compiling the same 200 comparisons many times. In a workload of 100 such types, sharing the test
reduced expansion from about 54 MB to 19 MB and median check time from 9.86 to 7.40 seconds. For a single interval the
median was 2.19 seconds either way. Worse, turning a short-circuit condition into a boolean returned by a helper can
change which branches the optimizer removes.

Typekin therefore shares the decision even when it emits the condition directly at several sites. The converse is also
useful: different typekin types can share a function when it needs only a common capability and leaves the decision
about validity to the type (ADR 0038).

## Rejected alternatives

- **Independent generators for each API.** They can disagree about the meaning of the same declaration even if each
  produces valid Rust in isolation.
- **One model for all families.** Integer ranges and text membership both restrict construction, but have different
  notions of membership and support different deductions. A universal model would still need those distinctions.
- **A second language for specifying generated Rust.** Describing syntax in another language duplicates Rust's own model
  without resolving which parts of a declaration determine behavior.
- **A shared function for every repeated expression.** In optimized comparisons, extracting a boolean helper changed one
  integer validation from 9 to 11 instructions and a parsing path from 15 to 17. Reusing a rule need not impose that
  cost on the generated program (ADR 0040).

## Consequences

A change to the meaning of a declaration affects both the operations it permits and the proofs that depend on it. The
generated code can differ between the stable and the nightly mode without giving the declaration a different meaning
(ADR 0041). A mistake in the common model affects both modes, so agreement between them alone does not establish
correctness.
