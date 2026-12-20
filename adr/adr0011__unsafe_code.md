# ADR 0011: Trust in generated unsafe code

- Status: Accepted

## Context

A constructor can establish that two operands lie in `-1000..=1000`. That fact rules out overflow in their `i32` sum,
but the compiler may still evaluate the sum to decide whether `(a + b) > a`. Telling it that overflow is impossible can
reduce the comparison to `b > 0`. A false assurance, however, can cause undefined behavior in a safe caller.

## Decision

The wrapper API stays safe. `unsafe_code = allow` permits generated code to rely on a proven fact when safe Rust cannot
express the same guarantee or optimization. `deny` means the expansion contains no unsafe code. The choice applies to
the whole declaration, including a bitflag's value type. It changes neither the accepted values nor the proof needed to
omit validation.

There are two gaps between the constructor and the comparison above. After a load, the compiler may know only that an
operand is an `i32`. Even if it knows the sum lies in `-2000..=2000`, that proves the addition fits in `i32`, not that
it fits back into the wrapper. Communicating the first fact can improve the comparison. Bypassing validation on the
strength of the second would admit invalid values.

### Authority for an assumption

Only a wrapper that controls construction can rely on validation of its stored operands (ADR 0013). A visible field can
hold any raw value. The following distinctions determine what an operation can assume:

- **Range and arithmetic (U1, U3).** A decoded integer read can assume the enclosing interval of the accepted domain
  when the representation does not already express it (U1). Unchecked addition, subtraction or multiplication needs a
  stronger fact: the mathematical result fits the primitive before any wrapping (U3, ADR 0005, E13).
- **Representation (U2, U5, U6).** The stored bits have to be valid at every target width. For `NonZero` the *encoded*
  value excludes zero (U2). For an enum every integer in the interval is a discriminant, so a range check suffices for
  reinterpretation; narrowing also requires proof of fit before conversion (U5). A pattern type has the same range
  requirement on writes, but every pattern value is already a valid underlying integer on reads (U6).
- **Borrowing (U7).** Rust guarantees that `NonZero<T>` has the layout of `T`, and all its values are valid `T`s. This
  justifies lending a shared reference to an unencoded value, not a mutable one that could write zero.
- **Publication (U8).** The unsafe promise belongs to a particular type's domain, not to its trait implementation.
  Vouching asserts that the published facts cover every value safe code can obtain, so other types can rely on them (ADR
  0026). A description alone carries no such authority.

### Who accepts the cost of safe output

A library can reasonably forbid unsafe expansions throughout its own wrappers. It cannot make that choice for unrelated
libraries that happen to share a copy of the macro: safe output can change an option's size or require a check on a
cross-crate conversion. The declaring crate's manifest is a useful default precisely because it belongs to that crate. A
crate-root lint is not generally visible in the item presented to an attribute macro.

The declaring crate's Cargo `unsafe_code` lint selects the default, including inherited workspace settings: `warn`,
`deny` and `forbid` select safe output, otherwise the default is `allow`. A declaration can override the default. Only
the builder can force `deny` across dependencies with `TYPEKIN_NO_UNSAFE=1`. This overrides an explicit `allow` without
making that preference a build error. A request that has no safe form still fails.

The exception for the builder has a different purpose. A build that excludes generated unsafe code needs to cover
dependencies whose authors did not anticipate that build. Rejecting every explicit permission would make those
dependencies unusable even where a safe construction exists. Conversely, silently substituting another representation
for an explicitly requested one would change the contract rather than merely the cost.

## Rejected alternatives

- **Per-declaration opt-out alone.** A crate-wide lint would diagnose generated code without selecting safe output.
- **Safe output by default, or permission only for locally checked casts.** The former rules out automatic enum storage
  with unchecked construction (ADR 0012). The latter adds a permission level without removing the dependence on correct
  proofs for validation. A second prover in every expansion would also duplicate that analysis.
- **U4 — unchecked division and remainder.** Range information already lets the optimizer remove redundant checks. A
  separate assertion of success adds another way to violate a safety precondition without a distinct benefit.
- **Debug checks as proof, or an assumption of the full predicate on reads.** Debug checks disappear in release builds.
  Repeating an opaque callback can cost as much as validation and its result need not stay true.
- **Unsafe publication traits.** A safe implementation could no longer describe a domain without vouching for it.
- **Hidden unsafe code or a Cargo feature for permission.** The former evades the caller's lint. Feature unification
  would give a dependency control over another crate's layout and API.

## Consequences

Rust's lint sees generated unsafe code at the type name. A crate-root `#![forbid(unsafe_code)]` can therefore reject an
expansion even though the macro cannot see that attribute when choosing the default.

`deny` can change borrowing and `Option` layout. It also leaves the wrapper's own domain unvouched, but does not prevent
the wrapper from relying on another type's promise. A false promise can carry an invalid value through safe code to an
unchecked operation. Rust's validity rules apply under either setting, including to values received by FFI.
