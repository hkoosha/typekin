---
type: governance
title: "Proof and storage safety"
description: "Trust boundaries, permitted unsafe forms, deny behavior and evidence."
sources:
  - resource: "typekin integral storage, shared unsafe emission, proof engines and ADRs 0005, 0011, 0012 and 0026"
---
# Proof and storage safety

A false proof can make safe generated code unsound. State what permits skipping each check. Distinguish the accepted domain from the published API domain under `refine`. A visible field can hold any raw value. Keep exact forms, tables and membership in agreement; over-approximate possible operation results, never the valid target set.

## What justifies skipping validation

- Establish both [domain views](../domains/numeric-domains.md) and the [closure evidence](../domains/closure.md) before removing checks.
- Follow [published-domain trust](../domains/within.md) for each capability and [packed window proofs](../domains/packed.md) for record fields. A trait implementation alone is not a vouch.
- Use [StoragePlan](../domains/storage.md) for every read and write. Check the hull and zero membership at every pointer width.
- Justify unchecked operations independently of debug checks. For U1 assume only the decoded integer hull, not a
  callback result. For U2 exclude zero after encoding at every width. For U3 prove the mathematical result fits before
  wrapping (ADR 0005, E13); closure of the wrapped result does not suffice. For U5 and U6 establish that the entire
  write lies in the represented interval before any narrowing cast. U7 permits only a shared borrow of unencoded
  storage. `deny` does not revoke a different source's U8 promise.

## Unsafe forms

- `unsafe_code = allow | deny` (type-wide) decides whether generated code uses `unsafe` where no safe form gives the
  same code: U1 `assert_unchecked` of the hull on reads of private fields, U2 `NonZero::new_unchecked` after validation,
  U3 `unchecked_add/sub/mul` for proven operations (U4 is a rejected form, ADR 0011), U5 enum storage built by a range
  test and `transmute` (narrow storage's enum by a cast and `transmute` after validation), U6 pattern-type storage
  written and read by `transmute` after validation (`storage = pattern`), U7 `AsRef<raw>` on `NonZero` storage by a
  pointer cast (to be replaced by `From<&NonZero<T>> for &T` once `rust-version` reaches 1.101), U8 the `unsafe` builder
  `vouched()` in the type's `IntKin`/`FloatKin`/`TextKin` constant, so targets trust the type's published domain (ADR
  0026). Each form keeps a `debug_assert!` of its assumption (U8: the verified forms). U1, rewritten storage, U3, and
  `proven` with every check a proof removes need a value field the type owns (`Cfg::owns_value`: private, hidden,
  declared by typekin, so not a user-declared bitflag value type): a visible field can hold any raw value, so there
  every operation validates its result.

## Safe output and proof obligations

`deny` publishes an unvouched domain instead of U8 and restores fully safe output (`NonZeroX::new`/`get()`, no
unchecked arithmetic, no read assumption, enum storage by a `match`, narrow storage as the plain narrow primitive
without its enum, no pattern storage (an error), no `AsRef<raw>` on `NonZero` storage); validated construction rejects
`NonZeroX::new`'s `None` with the invalid values. Every generated `unsafe` block and impl goes through
`zmachinery::lib::unsafe_block` or `zmachinery::lib::unsafe_impl`, which write the keyword and braces at the annotated
type's name, so rustc's `unsafe_code` lint reports it there and a `#![forbid(unsafe_code)]` consumer sets the lint in
its manifest or `unsafe_code = deny` on that type; never emit `unsafe` another way, and never `allow(unsafe_code)`. An
unsound proof or a wrong storage hull is undefined behavior under `allow`: the prover and the facts the forms assume are
verified once in `src/ztests/unit/t_domain_prover.rs` (ADR 0005); keep those sweeps, their reference evaluator, the Miri
tests, and the operator sweep (`test_proof_sweep.rs`) passing. The `STORAGE` assembly case pins why U5 exists
(`STORAGE_MATCH_OPERATIONS`).

See [configuration](configuration.md#unsafe-code-precedence) for the kill switch, manifest and per-type precedence. Use [proof sweeps and Miri](../commands.md) for safety and [assembly comparisons](assembly.md) for codegen claims.
