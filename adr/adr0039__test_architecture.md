# ADR 0039: Evidence at the boundary where a claim is observable

- Status: Accepted

## Context

A macro can emit the expected Rust tokens and still expose a private field, require an unintended trait bound or fail in
a constant expression. Conversely, a consumer can exercise many successful operations without exposing a single unsound
inference in a proof engine. Neither kind of observation establishes the other.

## Decision

### An absence can be observed in a successful build

The generated API is a contract with a consuming crate. Its primary evidence is what a consumer can and cannot do
through that API. For example, the absence of a conversion is a property of Rust's trait resolution. The absence of a
particular `impl` in an expansion does not establish it: a blanket implementation may supply the conversion.

For example, implementing `From<W>` can make `TryFrom<W>` available through the standard library even when the macro
never writes the latter. An assertion that becomes ambiguous when the conversion exists asks Rust the same question a
consumer asks. It also lets a single successful consumer build establish many such absences. About 45 cases formerly
requiring separate compilations admitted that treatment.

### When a failed build is evidence

The relevant boundary changes with the claim. A macro's own diagnostic is observable at expansion. A privacy error
requires the compiler to resolve the generated names. A proof that depends on a generic parameter may fail only at
instantiation. A rejected program is evidence only when the intended obligation caused the rejection.

Consider a conversion that is meant to fail because its source lies outside the target domain. If the example instead
uses a private tuple constructor, compilation fails before it can establish anything about the conversion. The
distinction is practical: 18 historical rejection cases accepted any build failure. Requiring attribution to the
intended case and diagnostic immediately exposed an additional non-constant call. Skipping unavailable wasm32 checks had
also hidden private construction and invalid constant expressions.

Attribution is what makes sharing a compiler invocation credible. A diagnostic whose primary location belongs to one
case cannot establish a second case, and an unrelated dependency failure establishes none of them. With that separation
the remaining fixtures could share compilation, reducing the measured time from about 42 to 8.6 seconds without treating
a failed batch as a collection of successful rejections (`c49ef40:adr/adr0039__test_architecture.md`).

### What a downstream example cannot establish

Suppose an optimizer removes validation for a division. All ordinary examples might still pass if the proof omitted a
single troublesome pair of operands. Running those examples in both expansion modes would repeat the mistake, since the
modes share the prover.

For claims about all possible inputs, the reference is independent of the generator. In particular, the soundness of an
arithmetic proof depends on agreement with Rust's arithmetic over the operands it covers (ADR 0005), not on agreement
between two expansions that share the same proof. Runtime cost has a different reference again (ADR 0040).

## Rejected alternatives

- **Expansion snapshots as the primary contract.** A snapshot detects incidental spelling and ordering differences but
  can miss a change in meaning caused by the surrounding crate.
- **A separate compilation for every assertion.** Most public behavior is observable in a shared consumer. Isolation
  adds information only when the environment or a compiler failure is part of the observation.
- **Examples or privileged access as substitutes for downstream use.** Examples illustrate selected uses. Extra
  visibility can conceal precisely the boundary a claim depends on.
- **Coverage inferred from a successful run.** Omitting checks with unavailable prerequisites makes success depend on
  the machine rather than on the properties under examination.

## Consequences

A change that preserves the public contract can alter the entire expansion without invalidating consumer evidence. The
reverse also holds: success on one compiler or target establishes nothing about a different one. Evidence for a
compatibility or safety claim can therefore cost substantially more than evidence for an ordinary API call.
