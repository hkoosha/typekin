# ADR 0011: Safety policy for generated code

- Status: Accepted

## Context

Validation can establish facts that Rust's types cannot express. Rechecking them at each use can introduce branches or
table loads. Allowing the optimizer to assume these facts makes an incorrect assumption a possible source of undefined
behavior in callers that use only safe Rust.

## Decision

`unsafe_code = allow` permits generated code to rely on a proven fact where safe Rust cannot express the same operation,
optimization or guarantee. `unsafe_code = deny` requires safe expansions. Neither setting exposes unsafe primitive
operations as wrapper methods or weakens validation.

The policy applies to the whole declaration, including a bitflag's value type. In order of precedence:

1. `TYPEKIN_NO_UNSAFE=1` forces `deny` throughout the build, dependencies included. The build tracks changes to the
   variable and rejects any set value other than `1`. It overrides an explicit `allow` without rejecting it, so a
   dependency's preference alone cannot prevent a safe build. Requests that require unsafe code still fail.
2. An explicit per-type setting takes precedence over the declaring crate's default.
3. The crate's `unsafe_code` lint in its Cargo manifest, including inherited workspace lints, selects `deny` for `warn`,
   `deny` or `forbid`. Otherwise the default is `allow`.

Generated unsafe blocks are visible to rustc's lint at the annotated type's name. A proc macro cannot see a crate-root
`#![forbid(unsafe_code)]`; the lint still applies even if the expansion policy permits unsafe code.

### Safety obligations

The justification for each unsafe operation must hold in release builds independently of debug checks. Proofs about
stored operands require exclusive control over construction (ADR 0013). A visible field can contain any raw value, so
its declared validation cannot justify assumptions about stored values or the omission of result checks.

- **U1 — reads.** Only assume a proven enclosing interval of the accepted integer domain after decoding a private field.
  Never assume a callback result. A storage type that already states the range needs no such assumption.
- **U2 — nonzero writes.** Validation or a proof must exclude zero after encoding at every target width before unchecked
  construction.
- **U3 — arithmetic.** Unchecked addition, subtraction and multiplication require a proof that the mathematical result
  fits (ADR 0005, E13). Closure under wrapping arithmetic alone does not suffice.
- **U5 — enum writes.** A range test before reinterpretation guarantees a valid discriminant because the enum covers the
  entire interval. For a narrowed enum, validation or proof must establish both fit and membership before the cast (ADR
  0012).
- **U6 — pattern storage.** A write requires the same range guarantee. The reverse conversion is unconditional: every
  value of the pattern type is a valid value of the underlying integer.
- **U7 — borrowing.** A shared reference to `NonZero<T>` can lend a `T` by pointer cast because Rust guarantees the same
  layout and every nonzero value is a valid `T`. This does not justify mutable access.
- **U8 — publication.** Calling `vouched()` on the `DOMAIN` of `IntKin`, `FloatKin` or `TextKin` asserts that the
  published domain covers every value safe code can obtain. A visible field therefore requires the full raw range.
  Publishing a domain without this assertion does not authorize the omission of checks (ADR 0026).

## Evidence

Exhaustive small-domain comparisons against Rust arithmetic and sampled wider cases test the range, zero and no-overflow
analyses independently. Release-mode Miri checks exercise valid representations and detect a forged out-of-range read.
In optimized x86-64 comparisons, a checked enum conversion retained a lookup table (ADR 0012). With U3 the compiler
reduced `(a + b) > a` to `b > 0` in cases where range hints alone did not produce that reduction.

## Rejected alternatives

- **Require each declaration to opt out separately.** A crate-wide lint would diagnose each use without selecting safe
  output. The manifest allows the crate to configure both the lint and the expansion policy in one place.
- **Default to `deny`, or permit only locally checked casts by default.** The first excludes automatic enum storage with
  unchecked construction. The second adds a policy level but still depends on correct proofs. Independent tests of the
  shared analyses avoid the cost of running a second prover in each expansion.
- **U4 — assume division or remainder succeeds.** An enclosing range can already eliminate redundant checks. A separate
  unchecked assertion adds a safety obligation without a distinct need. Keep Rust's checks.
- **Trust a debug-only validation or assume the entire predicate on every read.** The former proves nothing in release;
  the latter can repeat opaque work and cannot establish that a callback remains true.
- **Make the publication trait unsafe.** Safe implementations must be able to describe a domain without vouching for it.
  Put the unsafe promise on the data bound to the publishing type instead.
- **Hide unsafe spans or use a Cargo feature for policy.** The first evades the consumer's lint. Feature unification
  lets a dependency change another crate's layout and API. Only the builder controls the build-wide restriction.

## Consequences

`deny` removes unchecked operations and publishes unvouched domains. It can change borrowing and `Option` layout (ADR
0012). It does not disable proofs or prevent a target from relying on a different type's unsafe promise. A false proof
or broken promise can therefore propagate invalid values even through safe expansions, and cause undefined behavior
where an unchecked operation relies on it. Under either policy, foreign code must respect Rust's representation
invariants: even constructing a zero `NonZero` is undefined behavior.
