---
type: domain
title: "Packed records"
description: "Typed windows, fit proofs, canonical bits, getters, setters and nonzero storage."
sources:
  - resource: "typekin packed emitter and proof crate window checks; ADR 0029"
---
# Packed records

- `packed` (hidden, exporting the record and its values struct) takes a non-generic named-field struct and an unsigned
  fixed-width `repr` (no `usize`). Fields are typed: `bool` takes one bit, a primitive integer exactly its width, and a
  typekin integer type (integral wrapper, bitflag value, packed record) any window that provably holds it. Windows are
  proven, never masked: each wrapper field gets a constant rustc evaluates during `cargo check` (`typekin-proof`'s
  window check over the field type's `IntKin` domain) that its raw type is at least as wide as the window and, when
  wider, that its 8-bit table (exact; below 8 bits, where published), else its form, lies in the window's range (signed
  raw types sign-extend on read); a packed record's form is the hull of its claimed bits, `0..=` their mask. Unclaimed
  bits are zero, so the representation is canonical and raw `Eq`/`Hash` are field equality. `make` and `with_*` never
  validate vouched fields: they build behind a `debug_assert!`, through the same safe storage path as every other
  constructor; an unvouched wrapper field's value is masked to its window on encode, and `make`/setters then validate
  the record in release (panicking with its ingress message). Raw ingress (`try_make`, Serde) validates through one
  generated callback: unclaimed bits, then each wrapper field's `try_make`. Getters re-check through the field's
  `try_make` with an unreachable `Err`, which LLVM folds when the window implies validity (`within_read` is gone: the
  stable modes match on `try_make`, `konst = nightly` calls the const trait method `IntKin::read`). `with = non_zero` is
  opt-in: validation also rejects zero, and a constant proves some vouched field excludes zero, so `make` cannot panic.
  Encodings are typekin built-ins (v1: natural only); no user codecs. `unsafe_code` decides only whether the record
  vouches for its published domain (U8): packed writes no other `unsafe`.

See [domain publication](within.md), [proof safety](../governance/proof-safety.md) and [embedded facet modes](facets.md).
