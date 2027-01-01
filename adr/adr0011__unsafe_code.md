# ADR 0011: Trust in generated unsafe code

- Status: Accepted

## Context

A constructor can establish that two operands lie in `-1000..=1000`. That fact rules out overflow in their `i32` sum,
but the compiler may still evaluate the sum to decide whether `(a + b) > a`. Telling it that overflow is impossible can
reduce the comparison to `b > 0`. A false assurance, however, can cause undefined behavior in a safe caller.

## Decision

The type's API stays safe. By default the expansion contains no unsafe code. The Cargo feature `unsafe` of `typekin`
permits generated code to rely on a proven fact when safe Rust cannot express the same guarantee or optimization. The
choice applies to every typekin type of the build. It changes neither the accepted values nor the proof needed to omit
validation.

There are two gaps between the constructor and the comparison above. After a load, the compiler may know only that an
operand is an `i32`. Even if it knows the sum lies in `-2000..=2000`, that proves the addition fits in `i32`, not that
it fits back into the type. Communicating the first fact can improve the comparison. Bypassing validation on the
strength of the second would admit invalid values.

### Authority for an assumption

Only a type that controls construction can rely on validation of its stored operands (ADR 0013). A visible field can
hold any raw value. The following distinctions determine what an operation can assume:

- **Range and arithmetic (U1, U3).** A decoded integer read can assume the enclosing interval of the domain when the
  representation does not already express it (U1). Unchecked addition, subtraction or multiplication needs a stronger
  fact: the mathematical result fits the primitive before any wrapping (U3, ADR 0005, E13).
- **Representation (U2, U5, U6).** The stored bits have to be valid at every target width. For `NonZero` the *encoded*
  value excludes zero (U2). For an enum every integer in the interval is a discriminant, so a range check suffices for
  reinterpretation; narrowing also requires proof of fit before conversion (U5). A pattern type has the same range
  requirement on writes, but every pattern value is already a valid underlying integer on reads (U6).
- **Publication (U8).** The unsafe promise belongs to a particular type's domain, not to its trait implementation.
  Vouching asserts that the published facts cover every value safe code can obtain, so other types can rely on them (ADR
  0026). A description alone carries no such authority.

### Who accepts the risk of unsafe output

The two settings fail differently. Suppose a caller's own unsafe code builds the value 5000 of a type limited to
`-1000..=1000`. In safe output that is an invalid number, and the worst a proof error can do is store another one. In
unsafe output the first read is undefined behavior. What safe output costs instead is visible and bounded: a repeated
check on a conversion, or a larger option. An author who only asked for a range has not weighed the first outcome
against the second. **Generated code is therefore safe unless the build permits otherwise.** Measuring the cost first
and then permitting unsafe code is possible; noticing an assumption nobody knew about is not.

The question is the same for every type: does this program trust typekin's proofs as it trusts the compiler's? The
proofs are verified once, in typekin's own tests, so no declaration has better or worse evidence than its neighbor. An
answer per type or per crate would offer distinctions without evidence to base them on. One feature asks the question
once.

Most of the benefit also crosses types. A `Percent` in one crate saves a check in another crate only if `Percent`
vouches. If each crate decided for itself, an application could measure the cost of that check and still have no way to
remove it.

### What one feature costs

Cargo unifies features over the dependency graph. One crate that enables `typekin/unsafe` switches it on for every
typekin type of the build, in crates that never asked for it. That exposes their users to the risk above and can change
the size of an option or remove the borrow of a raw value (ADR 0012). A workspace crate with `#![forbid(unsafe_code)]`
then fails to compile, because its expansions contain `unsafe`. A published library should leave the feature to the
application, but nothing enforces that.

The smaller surface is worth this because the builder has the last word. `TYPEKIN_NO_UNSAFE=1` overrides the feature:
all generated code of the build is safe, whichever crate enabled it. A feature cannot express that refusal, since
unification only adds. A variable can, because only whoever runs the build sets it. Unset and `0` leave the feature
alone. Any other value stops the build: a certification build that misspells its refusal should not silently contain
unsafe code.

Under the refusal a request that has no safe form still fails. Silently substituting another representation for an
explicitly requested one would change the contract rather than merely the cost.

## Rejected alternatives

- **A key on each declaration, with the crate's `unsafe_code` lint level as its default.** It gives each author control
  over their own types, which no dependency can change, and the manifest states the crate's choice. But it needs three
  sources with an order of precedence. An ordinary lint level acquires a second meaning, and the macro has to find it in
  the compiler's arguments, where a crate-root attribute does not appear. An application still cannot obtain vouched
  sources from its dependencies. The control it adds is between types whose evidence is the same.
- **Unsafe output by default.** It gives smaller options (ADR 0012) and fewer checks to authors who did not ask for
  them, and with them undefined behavior from a broken assumption that they did not know about.
- **A feature that forbids unsafe code.** Any dependency could impose it on the whole build, and none could undo it.
- **Permission only for locally checked casts.** It adds a permission level without removing the dependence on correct
  proofs for validation. A second prover in every expansion would also duplicate that analysis.
- **U4 — unchecked division and remainder.** Range information already lets the optimizer remove redundant checks. A
  separate assertion of success adds another way to violate a safety precondition without a distinct benefit.
- **U7 — a pointer cast to borrow the raw value of a `NonZero`.** Rust has a safe conversion for it since 1.101. A cast
  would only add an assumption about the layout, and make borrowing depend on whether unsafe code is allowed.
- **Debug checks as proof, or an assumption of the full predicate on reads.** Debug checks disappear in release builds.
  Repeating an opaque callback can cost as much as validation and its result need not stay true.
- **Unsafe publication traits.** A safe implementation could no longer describe a domain without vouching for it.
- **Hidden unsafe code.** It evades the caller's lint.

## Consequences

Rust's lint sees generated unsafe code at the type name, so a crate that denies or forbids unsafe code learns which of
its types are affected.

The feature can change `Option` layout. Without it a type's own domain stays unvouched, so a conversion from a generated
type is checked at run time even where a proof shows that it cannot fail. That does not prevent the type from relying on
a handwritten type's promise. A false promise can carry an invalid value through safe code to an unchecked operation.
Rust's validity rules apply under either setting, including to values received by FFI.

Safe and unsafe output are two programs to test. Evidence about one does not carry over to the other (ADR 0039).
