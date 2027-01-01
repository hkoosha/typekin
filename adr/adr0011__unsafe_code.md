# ADR 0011: Trust in generated unsafe code

- Status: Accepted

## Context

A constructor can establish that two operands lie in `-1000..=1000`. That fact rules out overflow in their `i32` sum,
but the compiler may still evaluate the sum to decide whether `(a + b) > a`. Telling it that overflow is impossible can
reduce the comparison to `b > 0`. A false assurance, however, can cause undefined behavior in a safe caller.

## Decision

The type's API stays safe. `unsafe = allow` permits generated code to rely on a proven fact when safe Rust cannot
express the same guarantee or optimization. `deny` means the expansion contains no unsafe code. The choice applies to
the whole declaration, including a bitflag's value type. It changes neither the accepted values nor the proof needed to
omit validation. `deny` is the default.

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
`-1000..=1000`. Under `deny` that is an invalid number, and the worst a proof error can do is store another one. Under
`allow` the first read is undefined behavior. What `deny` costs instead is visible and bounded: a repeated check on a
conversion, or a larger option. An author who only asked for a range has not weighed the first outcome against the
second. **Generated code is therefore safe unless the declaring crate permits otherwise.** Measuring the cost first and
then permitting unsafe code is possible; noticing an assumption nobody knew about is not.

A library can reasonably permit unsafe expansions throughout its own typekin types. It cannot make that choice for
unrelated libraries that happen to share a copy of the macro: it would expose their users to the risk, and can change an
option's size. The declaring crate's manifest is a useful place for the choice precisely because it belongs to that
crate. A crate-root lint is not generally visible in the item presented to an attribute macro.

The declaring crate's Cargo `unsafe_code` lint selects the default, including inherited workspace settings: `allow`
permits unsafe output. `warn`, `deny` and `forbid` do not, and neither does the absence of a level: Rust itself allows
unsafe code there, but the crate has not said so. A declaration can override the default. Only the builder can force
`deny` across dependencies with `TYPEKIN_NO_UNSAFE=1`. This overrides an explicit `allow` without making that preference
a build error. A request that has no safe form still fails.

The exception for the builder has a different purpose. A build that excludes generated unsafe code needs to cover
dependencies whose authors did not anticipate that build. Rejecting every explicit permission would make those
dependencies unusable even where a safe construction exists. Conversely, silently substituting another representation
for an explicitly requested one would change the contract rather than merely the cost.

## Rejected alternatives

- **Per-declaration permission alone.** A crate that permits unsafe code throughout would repeat it on every type, and
  its manifest could state the opposite.
- **Unsafe output by default.** It gives smaller options (ADR 0012) and fewer checks to authors who did not ask for
  them, and with them undefined behavior from a broken assumption that they did not know about.
- **Permission only for locally checked casts.** It adds a permission level without removing the dependence on correct
  proofs for validation. A second prover in every expansion would also duplicate that analysis.
- **U4 — unchecked division and remainder.** Range information already lets the optimizer remove redundant checks. A
  separate assertion of success adds another way to violate a safety precondition without a distinct benefit.
- **U7 — a pointer cast to borrow the raw value of a `NonZero`.** Rust has a safe conversion for it since 1.101. A cast
  would only add an assumption about the layout, and make borrowing depend on whether unsafe code is allowed.
- **Debug checks as proof, or an assumption of the full predicate on reads.** Debug checks disappear in release builds.
  Repeating an opaque callback can cost as much as validation and its result need not stay true.
- **Unsafe publication traits.** A safe implementation could no longer describe a domain without vouching for it.
- **Hidden unsafe code or a Cargo feature for permission.** The former evades the caller's lint. Feature unification
  would give a dependency control over another crate's layout and API.

## Consequences

Rust's lint sees generated unsafe code at the type name. A crate-root `#![forbid(unsafe_code)]` can therefore reject an
expansion that the manifest or the declaration permits, even though the macro cannot see that attribute.

Permission can change `Option` layout. Under `deny` the type's own domain stays unvouched, so by default a conversion
from a generated type is checked at run time even where a proof shows that it cannot fail. That does not prevent the
type from relying on another type's promise. A false promise can carry an invalid value through safe code to an
unchecked operation. Rust's validity rules apply under either setting, including to values received by FFI.
