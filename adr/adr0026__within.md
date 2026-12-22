# ADR 0026: Published domains and `Within` proofs

- Status: Accepted

## Context

Every integer percentage in `0..=100` fits in a byte, but not every byte is a percentage. The target may know the source
only through a type alias from another crate. It cannot inspect the declaration, and trusting a claim that any safe
implementation can make would put the target's storage invariants at risk.

## Decision

### Where the two declarations meet

The source knows what values it can supply, but not which future types will consume them. The target knows which values
it accepts, but its macro sees only a path to the source. Rust's type checker, unlike either macro invocation, resolves
that path through aliases and crate boundaries. Publishing facts as associated constants lets constant evaluation bring
the two descriptions together after name resolution.

`Within` is a target-owned proof of exact conversion and containment. It grants `Make` only if the compiler can
establish that the source's entire published set converts without loss into values accepted by the target. The source
contributes its public domain, not a private refinement. The target accounts for its own refinement (ADR 0006). A
primitive contributes its full range. The proof applies to the raw value of that source, including an intermediate
selected by `via` (ADR 0025).

For a concrete percentage and byte, the compiler already knows both types when checking the declaration. If the source
depends on a generic parameter, the answer can differ between instantiations. In that case the obligation travels with
the conversion: a successful check of a generic definition alone cannot establish that every substitution works.

### Which facts suffice

A source containing 1, 2 and 3 and a target containing just 1 and 3 have identical extremes. A proof comparing endpoints
would pass in both directions. Conversely, a representation that includes 2 merely because it lies between the endpoints
could reject a perfectly valid conversion in the other direction.

**Proofs account for holes and precision.** Integer evidence describes bounded arithmetic progressions at each pointer
width or exhaustive membership for an eight-bit source. Extremes alone cannot exclude a hole. Float evidence
distinguishes NaN and the two zeros as well as intervals at the source precision. Same-kind float conversion, `f32` to
`f64` and provably exact integer-to-float conversion qualify (ADR 0004). A counterexample and insufficient evidence both
prevent compilation; only the former establishes that containment is false.

### Who is entitled to make the promise

Even an exact subset calculation compares descriptions. A safe trait implementation could describe a percentage and
return the raw value 255. Worse, if evidence were transferable, a type could copy another type's accurate description
without making any unsafe assertion of its own. Neither the calculation nor the fact that the description originally
came from a macro would protect the target.

**Publication and trust are separate.** A proof trait associates a domain with its owner, for example
`<Source as IntKin>::DOMAIN: IntDomain<Source>`. `FloatKin` and `TextKin` bind their facts the same way. The traits are
safe to implement. Only an unsafe vouch asserts that every value obtainable in safe code satisfies all the published
bounds. A visible field therefore admits every raw value. The assertion is invariant in the owner type: neither a
different type nor a subtype can lend its promise, and changing the facts invalidates it (ADR 0011).

For primitives and vouched sources, containment justifies construction without another validation. An unvouched source
still needs the subset proof, but its actual value also undergoes validation and can cause a panic. A `checked` target
rejects this friendship at compile time rather than admitting that failure path.

### Why the interface outlives a macro version

A source library and its consumer need not upgrade their procedural macros in lockstep. If each macro version owned its
own trait, two otherwise identical domain descriptions could name unrelated Rust types. Putting the proof interface
behind optional shared methods would recreate the problem for a library that chooses inline methods.

**The proof interface is independent of expansion mode.** The separately versioned `no_std` crate `typekin-proof`
defines the traits, domain types and proof rules shared across macro versions. An unavailable fact conveys no guarantee.
Associated constants cross compiler compatibility settings without requiring constant trait calls (ADR 0010).
Incompatible versions have distinct trait identities rather than different meanings for the same facts.

**The crate holds only what macro versions must share.** Cargo unifies every compatible version of `typekin-proof` in a
build, while each macro version pins its own expansion logic. The crate therefore holds what expansions name (the
traits, the domain types, and the engine entry points with the types of their arguments, such as a closure proof's
operation, overflow policy and operand) and the engines that macro expansion and constant evaluation must run
identically. Logic only the macro uses stays in the macro, even where it reads the same types. Sharing an engine keeps
expansion and constant evaluation in agreement; sharing macro-only logic gains nothing and would let a later compatible
release change an older macro's proofs without a compile error.

## Rejected alternatives

- **Source-side `Within`.** The published set is safe as a source bound, not as a target acceptance test. Publishing
  exact acceptance would expose private refinements. A public unchecked constructor would be unsound if safe; even an
  unsafe one would move responsibility for the target's invariant to other crates and macro versions.
- **Copied declarations, companion modules or inherent proof items.** Copies drift, aliases hide module paths, and even
  hidden inherent names can collide. A handle to a collection of methods or tuples still reserves a name and makes
  readers responsible for associating data with the right owner.
- **Exclusion of all floats.** Same-kind containment and exact widening require no rounding.
- **Separate trust traits or a transferable voucher.** These separate the promise from the facts it covers. An unsafe
  publication trait also rules out safe, unvouched publishers.
- **Proofs in the facet crate or repeated in each expansion.** The former ties proof identity to optional traits; the
  latter repeats compilation and risks different answers from macro and constant evaluation.

## Consequences

Aliases and re-exports preserve the evidence, but a target cannot grant `Within` to a downstream type it cannot name.
Bounded proof work can rule out a valid conversion. A false vouch or an unsound implication can lead to undefined
behavior when storage or reads rely on a validation that never ran.
