---
type: domain
title: "Closure proofs"
description: "Soundness, evidence, budgets, enumeration and structural shortcuts."
sources:
  - resource: "typekin domain closure engine, integral proof emission and t_domain_prover; ADR 0005"
---
# Closure proofs

## Interval proofs and proof requests

- Closure proofs (`domain::closure`) decide at expansion time that an operation on valid operands always yields a valid
  result, at every pointer width. Only integer domains with an exact form at every width (`closure_form`: plain
  intervals, holes, lenses, and periodic atoms such as `mul`), without `valid` callbacks, qualify; results carry a
  congruence (`+`, `-`, `*`) and known bits (`&`, `|`, `^`, `>>`, `<<`) beside their interval (ADR 0005 E16-E26). Every
  proof step needs written evidence (`EVIDENCE` rows by `Rule`, which a unit test shows complete). The `proven` flag is
  on by default for every integer; a proof evaluates at most `DEFAULT_WORK` (64) operand part pairs per width, or
  `MAX_WORK` (256) with `with = max_proof_budget` or `prove = [...]`, widening larger operands by merging their nearest
  parts (E27) and checking results against the exact domain; a form of more than `MAX_PIECES` pieces gets no proof.
  `prove = [...]` lists operations that must be proven (beside `without = proven` it is an error): expansion fails with
  a counterexample when one is not closed over the API domain, or when the emitters still validate it (`slot_proven`,
  `core_fwd_closed`, over the accepted domain); a right-hand side type (`div(u8)`) must be a friend holding the
  operator's capability, the wrapper's own primitive by default. `Neg`/`abs`'s structural proofs don't depend on the
  flag. Proven results construct through `_proven`, which skips validation in release builds, and a proof also removes
  checks the domain makes impossible (`check_free`: `sequential`'s overflow tests and its `Neg` test), so a wrong proof
  stores an invalid value, or reaches undefined behavior under `unsafe_code = allow` (the default): keep proofs sound
  over-approximations, keep the exhaustive `u8`/`i8` soundness tests and the prover verification of
  `src/ztests/unit/t_domain_prover.rs` (every domain of one and two intervals of narrow types against a reference
  evaluator on Rust's own arithmetic, sampled wide types; ADR 0005), and keep `_proven`'s `debug_assert!`. A proof for
  same-type operands applies only to the same-type impls. Proven items carry a generated "Cannot fail validation" doc
  line, only where the proof also holds over the API domain (`domain`), which it names.

## Enumeration over callbacks

- `prove` entries over `valid` callbacks are proven by enumeration (ADR 0005 E28, E29) where the type is `u8` or `i8`,
  owns its value field, and validates in constants (`validation_konst`: a stable milestone or `nightly`), without `refine`
  or the `checked` overlay (`Maker::enumerable`). Each listed entry becomes a hidden constant of the carrier
  (`make_closure_proofs`) that calls `typekin-proof`'s closure engine (`within`) over the type's 8-bit table, in every
  mode, and fails with the first valid operand whose result validation rejects
  (`Small + Small not closed: result rejected by is_small: 1 + 100 = 101`), forced as a `refine` proof is (non-generic:
  `cargo check`; generic: every constructor, `forced_proofs`). The entry then builds through `_proven` (`Maker::proven`
  asks `Enumeration::covers`); only listed entries do, since a constant that fails fails the build. Keep the engine's
  verification in `t_domain_prover.rs` (`enumeration`: every 8-bit operand against the reference evaluator).

## Negation and absolute value

- `Neg` and `abs` skip validation only when the resolved domain proves the result valid: symmetric atoms for `Neg`, and
  additionally non-negative intervals and positive predicates for `abs`, with no callbacks and the generated
  `_or_panic`. The proof is structural per atom and must stay conservative.

Check both [domain views](numeric-domains.md#accepted-and-api-domains), the [operator implementation](operators.md) and the [safety policy](../governance/proof-safety.md).
