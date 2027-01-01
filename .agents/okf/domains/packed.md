---
type: domain
title: "Packed records"
description: "Typed windows, fit proofs, canonical bits, getters, setters and nonzero storage."
sources:
  - resource: "typekin packed emitter and proof crate window checks; ADR 0029"
---
# Packed records

- `packed` (hidden, exporting the record and its values struct) takes a non-generic named-field struct and an unsigned
  fixed-width `repr` (no `usize`). Each `#[bits(LO..HI)]` or `#[bit(N)]` claims a nonempty, disjoint window inside
  `repr`, bit zero least significant. The field's visibility and documentation follow its accessors. Fields are typed:
  `bool` takes one bit, a primitive integer exactly its width, and a typekin integer type (integer-backed type, bitflag
  value, packed record) any window that provably holds it. Masking is not a fit proof. Each type field gets a
  constant rustc evaluates during `cargo check` (`typekin-proof`'s
  window check over the field type's `IntKin` domain) that its raw type is at least as wide as the window and, when
  wider, that its 8-bit table (exact; below 8 bits, where published), else its form, lies in the window's range (signed
  raw types sign-extend on read); a packed record's form is the hull of its claimed bits, `0..=` their mask. Unclaimed
  bits are zero, so the representation is canonical and raw `Eq`/`Hash` are field equality. `make` and `with_*` never
  validate vouched fields: they build behind a `debug_assert!`, through the same safe storage path as every other
  constructor; an unvouched type field's value is masked to its window on encode, and `make`/setters then validate
  the record in release (panicking with its ingress message). Raw ingress (`try_make`, Serde) validates through one
  generated callback: unclaimed bits, then each type field's `try_make`.
- Getters re-check through the field's `try_make` with an unreachable `Err`, which LLVM folds when the window
  implies validity. Constant getters require a `const` `try_make` of every field type; `without = konst` permits runtime
  getters without relaxing the fit proof.
- `overlay = non_zero` is off by default. With it, validation also rejects zero, and a constant proves some typekin field, vouched
  or not, excludes zero, so packing valid fields cannot produce zero. A record with an unvouched field is validated, so
  a zero from a wrong domain panics before it is stored. Only the natural low-bit encoding is supported; no user
  codecs or cross-field predicates. `overlay = unsafe`, which a record takes beside its features (`debug`, `equality`, `ordering`, `serde`, `non_zero`), decides only whether the record
  vouches for its published domain (U8): packed writes no other `unsafe`. Whether `make` validates depends on the
  overlays of the field types. `{Type}Values` derives `Eq` only beside `PartialEq`.

See [domain publication](within.md), [proof safety](../governance/proof-safety.md) and [expansion modes](facets.md).
