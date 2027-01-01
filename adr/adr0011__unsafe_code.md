# ADR 0011: Trust in generated unsafe code

- Status: Accepted

## Context

A constructor can establish that two operands lie in `-1000..=1000`. That fact rules out overflow in their `i32` sum,
but the compiler may still evaluate the sum to decide whether `(a + b) > a`. Telling it that overflow is impossible can
reduce the comparison to `b > 0`. A false assurance, however, can cause undefined behavior in a safe caller.

## Decision

The type's API stays safe. By default the expansion contains no unsafe code. The author of a type permits it for that
type with the overlay `unsafe` (ADR 0014). Generated code can then rely on a proven fact when safe Rust cannot express
the same guarantee or optimization. Whoever runs the build can overrule every author, in either direction, with the
environment variable `TYPEKIN_UNSAFE`. Neither choice changes the accepted values or the proof needed to omit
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

Safe and unsafe output fail differently. Suppose a caller's own unsafe code builds the value 5000 of a type limited to
`-1000..=1000`. In safe output that is an invalid number, and the worst a proof error can do is store another one. In
unsafe output the first read is undefined behavior. What safe output costs instead is visible and bounded: a repeated
check on a conversion, or a larger option. An author who only asked for a range has not weighed the first outcome
against the second. **Generated code is therefore safe unless the author of the type permits otherwise.** Measuring the
cost first and then permitting unsafe code is possible; noticing an assumption nobody knew about is not.

The author is the one who can weigh it. Typekin's proofs are verified once, in typekin's own tests, so no declaration
has better proofs than its neighbor. What differs is how values reach a type. One type is filled only through its
constructors. Another is also read from a C structure or from mapped memory, where nothing has checked it. The author
knows which of the two it is, and that decides whether a value outside the domain can occur at all. The declaration
already states the domain, so the trust in it belongs there too. `overlay = [sequential, unsafe]` shows a reviewer both
at once.

A permission that belongs to one type also ends with it. No dependency can switch on unsafe output for the types of
another crate, and a library can use it for its own types without deciding anything for the types of its users.

### The builder has the last word

Most of the benefit crosses types. A `Percent` in one crate saves a check in another crate only if `Percent` vouches.
The target's own permission does not help, because the promise concerns the values of the source. If only authors
decided, an application could measure the cost of that check in a dependency and still have no way to remove it. The
opposite need exists too: a certification build may have to exclude generated unsafe code whatever the authors of its
dependencies decided. Both are judgments about the whole program, which only the person who builds it can make.

`TYPEKIN_UNSAFE=always_required` therefore permits unsafe output for every typekin type of the build, dependencies
included, and `always_forbidden` for none of them. With `auto`, or without a value, each author's choice holds. A
variable fits this role because only whoever runs the build sets it. A published crate cannot impose it on the crates
that depend on it, and unlike a Cargo feature it can express a refusal.

Any other value stops the build. A certification build that misspells its refusal should not silently contain unsafe
code. A build that misspells its request should not be measured as if the request had been granted.

`always_required` is the builder's choice, and so are its costs. It reaches types whose authors never weighed the risk
above. It can change the size of an option, and a small type can lose the borrow of its raw value that it has by default
(ADR 0012). A workspace crate with `#![forbid(unsafe_code)]` fails to compile, because its expansions then contain
`unsafe`. What an author asked for by name still holds: a named storage keeps its representation, and `plain_storage`
keeps the borrow too (ADR 0012).

Under the refusal a request that has no safe form still fails. Silently substituting another representation for an
explicitly requested one would change the contract rather than merely the cost.

## Rejected alternatives

- **One Cargo feature for the whole build.** It asks a single question: does this program trust typekin's proofs as it
  trusts the compiler's? But Cargo unifies features over the dependency graph, so one crate that enables it answers for
  every typekin type of the build. Authors who never asked for unsafe output get its undefined behavior and its changed
  layouts. A library cannot refuse it for its own types, and a workspace crate with `#![forbid(unsafe_code)]` stops
  compiling because of a line in another crate's manifest. Advice to leave the feature to applications would not be
  enforced by anything.
- **A key on each declaration, with the crate's `unsafe_code` lint level as its default.** It also gives each author
  control over their own types. But the answer then comes from three sources with an order of precedence: the key, the
  lint level and the builder's variable. An ordinary lint level acquires a second meaning, and the macro has to find it
  in the compiler's arguments, where a crate-root attribute does not appear. The key would also be a second way to
  adjust a type beside the overlay list, which can already hold a layer with a say on one thing.
- **A variable that can only forbid.** An application could not obtain vouched sources from its dependencies, which is
  where most of the benefit lies.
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

The permission can change `Option` layout. Without it a type's own domain stays unvouched, so a conversion from a
generated type is checked at run time even where a proof shows that it cannot fail. That does not prevent the type from
relying on a handwritten type's promise. A false promise can carry an invalid value through safe code to an unchecked
operation. Rust's validity rules apply in either case, including to values received by FFI.

Whether the output of a type contains unsafe code depends on the declaration and on the build. An author who needs the
same layout in every build names a storage that does not depend on the permission (ADR 0012).

Safe and unsafe output are two programs to test. Evidence about one does not carry over to the other (ADR 0039).
