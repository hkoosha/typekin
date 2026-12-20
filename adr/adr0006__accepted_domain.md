# ADR 0006: Public and accepted integer domains

- Status: Accepted

## Context

A producer may guarantee more than its consumers need. Requiring consumers to use the tightest bound couples their
conversion and containment proofs to the producer's validation policy. A private callback can even make a useful public
bound impossible to prove.

## Decision

For integer wrappers, including bitflag values, distinguish the **API domain** described by `domain` and the root
`valid` callbacks from the **accepted domain** used to construct values. Without `refine` they coincide.

```rust
#[typekin::integral(domain = ..=100, refine = ..=63)]
struct Pct(u8);
```

`Pct::try_make(64)` fails. A consumer must still allow for `100`. Bitwise OR preserves the accepted set because only six
bits can be set, but not the API domain: `64 | 63` is `127`. The operation can skip validation without promising public
closure.

`refine` requires an explicit `domain`. Use `refine = SET` to replace the set tested at ingress, or
`refine = [domain = SET, valid = CALLBACKS]` to add private callbacks. In the latter form the set defaults to `domain`.
Test that set first, then the root callbacks, then the private ones, in declaration order.

### Containment is mandatory

Prove at every pointer width that every accepted value satisfies the API contract. The root callbacks are common to
both. For a set alone, require exact inclusion in `domain` (ADR 0005, E9–E11). With private callbacks, the set may
extend outside `domain` only if the callbacks reject every value in the difference.

Check that difference exhaustively at compile time within a fixed work budget per width. Include root callbacks when
validation is const; ignoring them can reject a sound refinement but cannot admit an unsound one. Private callbacks must
be const-callable whenever this proof needs them, independently of `konst`. Require the proof for each constructed
generic instantiation. An unprovable inclusion, excessive work or a surviving value is an error.

### Which domain applies

- Publish the API domain as the source proof in `IntKin::DOMAIN` (ADR 0026). It also determines lossless conversions.
- Use accepted validation for incoming values, operation results, diagnostics and target proofs. Storage and
  optimizations may rely only on established facts about accepted values. The optional extremes and their text in
  `DOMAIN` describe accepted values, not the source proof (ADR 0023).
- Require closure over **both** domains for `prove` and public closure claims (ADR 0005). For example, division on
  `..=100` can produce zero, so a refinement to `1..=100` defeats an API-only proof.

## Rejected alternatives

- Publishing the refinement or deriving conversions from it makes dependent code sensitive to private policy. Treating a
  missing `domain` as the full primitive gives consumers no useful bound.
- Requiring the set alone to imply the bound even with private callbacks duplicates their work. Sampling callback
  results is unsound: a single missed value can invalidate a consumer's unchecked construction.
- Adding callbacks to the set algebra would require rules for opaque calls under union and complement. A separate
  conjunction keeps their evaluation order explicit.
- Extending integer refinement to floats would require separate reasoning about the difference of two float domains,
  including signed zeros and NaN. Exact containment for some float forms (ADR 0004) does not provide bounded enumeration
  of callback exceptions or the integer storage benefits.

## Consequences

A consumer may fail to prove containment even when every accepted value would fit. Changing `refine` can change which
inputs succeed, the available extremes and the storage layout without changing the advertised source bound.
