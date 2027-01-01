# ADR 0038: Shared behavior through capability traits

- Status: Accepted

## Context

An operation such as appending a character has a common meaning for `String`-backed types. Whether the result is valid
depends on the type. Generating the whole operation for every type repeats compiler work, while sharing the whole
operation without a validation boundary would allow an edit to violate the type's invariant.

## Decision

### Sharing the edit without sharing the invariant

A generic operation that only looks for a separator needs a slice. Requiring a `String` would exclude a boxed name or a
static protocol tag for no reason. Appending a character, on the other hand, needs ownership of a growable buffer.
Giving every readable text a mutable view to make the append possible would let an arbitrary caller change a valid name
without a check.

Public, statically dispatched traits in `typekin::facet` express capabilities that typekin types have in common. The
boundary follows what a caller needs. Reading a string slice requires less than editing an owned string; attempting
construction requires less than infallible construction. A generic caller can depend on one without the other.

The same separation applies on the way back from the edit. Shared code can attempt to construct a value from the new
spelling. It cannot require an infallible constructor merely for convenience: that would add a way to manufacture a
value to types that intentionally offer only checked construction.

The type determines how to read its value, validate a candidate and report failure. Shared operations depend on that
public contract, not on the field representation. A more specific implementation can exploit a fact about the type, such
as a proof that a result is always valid. Both forms express the same operation (ADR 0001). Where a shared
implementation would lose a constant call, the operation stays with the type (ADR 0041).

A private string restricted to digits illustrates why the type sometimes takes over the operation. Appending `7` cannot
invalidate the previous digits. Rechecking only the new suffix is sound when the operation starts with a valid value. It
would be unsound to expose a general hook taking arbitrary bytes and an offset and trust the caller's claim that the
prefix had already passed. A public trait method is callable even by code that has never seen the generated
implementation (ADR 0032).

### What still belongs to the consuming crate

Sharing a body does not transfer the authority to grant an operation. In particular, a position may support subtraction
of another position while reserving subtraction of an offset for the type author's own implementation. Both might
compute an integer difference, but the result types need not even agree (ADR 0020).

Moving the calculation can also change the result without changing its signature. In a build with opposite overflow
settings in the two crates, a concrete `u32` addition in the facet library followed the library's setting even after
inlining. Calling the primitive through `core::ops::Add` followed the consumer in both directions: panic with the
consumer's checks enabled, wrap with them disabled. This is why the consumer's arithmetic contract constrains how far
sharing goes (ADR 0009).

## Evidence

The aim is to avoid making the compiler parse and type-check the same body once per declaration. Static dispatch can
still produce specialized code for each type that uses it. Those are different stages, so a reduction in check time need
not mean either a smaller executable or runtime dispatch.

In a 200-type integer workload (`5df8dc1:xscript/facet_bench.py`), sharing forwards, conversions and counter operations
reduced median warm check time from 2.84 to 2.10 seconds. Both executables had 247,123 bytes of code. This is evidence
for sharing compiler work, not for the cost of any one operation (ADR 0040).

## Rejected alternatives

- **A trait per overlay or per compiler milestone.** Neither describes the capabilities of a resolved declaration.
  Different overlay combinations can yield the same operation, and a change in const support need not change its
  meaning.
- **Undocumented construction hooks.** A hook available through a public trait is callable by downstream code. Its
  safety cannot depend on the caller being a generated method.
- **Blanket permission or proof specializations.** A blanket implementation can overlap a more specific one or apply a
  proof to operands it does not cover. A separate marker for every combination has the same coherence problem.
- **A separate handwritten catalogue of shared methods.** The shared and the inherent definitions could disagree about
  validation, arithmetic or failure handling.
- **Proof engines and a separate `Bounded` trait in the facet library.** Domain facts would then change with the
  behavior library. A common proof interface makes them available independently of sharing (ADR 0023, ADR 0026).

## Consequences

Generic code can express its requirements without naming a representation. The traits themselves become public API,
including their construction and failure semantics. Moving an operation across a crate boundary also makes the origin of
its arithmetic policy significant: inlining alone does not transfer the consumer's overflow settings (ADR 0009).
