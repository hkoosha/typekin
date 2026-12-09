# ADR 0063: `konst = read`

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/zmachinery/zz_lib.rs` (`Konst::Read`, `Konst::read_skips`),
  `typekin-macros/src/integral/cfg.rs` (`Cfg::konst_validating`, `helper_konst`, `lit_macro`),
  `typekin-macros/src/integral/forward.rs` (`fwd_konst`, `core_konst_validating`), `typekin-macros/src/text/maker.rs`
  (`Cfg::read_skips`, `validating_konst`), `typekin-macros/src/bytes.rs`, `typekin-macros/src/packed.rs`,
  `typekin-macros/src/bitflag.rs`; amends ADR 0062

## Context

ADR 0062 left `konst = none | stable | nightly` and noted that a `valid` callback that is not a `const fn` needs
`konst = none`. That also takes `const` from every read: `raw()` stays const by construction, but `count_ones`,
`leading_zeros`, `is_sign_negative`, `precedes`, a duration's `count`, bytes' `bytes`, and the rest become plain
functions although none of them calls the callback. The removed `without = konst_try_make` covered half of this case; no
level covers it now.

## Decision

- `konst = read` sits between `none` and `stable`: it enables what `stable` enables, except functions that call code the
  user wrote. A `Konst` value decides it (`Konst::read_skips(has_callbacks)`), not a `Konsts` group: the groups mix
  reads and validating functions (`value` holds `precedes` and `next`, `core_int` both `count_ones` and `abs`).
- Code the user wrote is the `valid` callbacks (`refine`'s included), and for text also `parsed`'s `FromStr`. Without
  any, `read` equals `stable`, whatever the domain: typekin's own validation is const code.
- With callbacks, these lose `const`: `try_make` and `is_valid`, `within_read`, `next` and its relatives, the `core_*`
  forwards whose result may fail validation (`Body::fails`), the private validating helpers, the literal macro (an
  explicit `with = lit_macro` is an error), and bytes' `try_from_bytes`. `raw()`, `into_inner`, the read forwards,
  `precedes`, `make_clamped`, `message()`, and the published constants keep it.
- A `&'static str` text accepts `parsed` under `read`; under `stable` its diagnostic now suggests `konst = read`.
- `packed` rejects `read`: its validation is a generated callback through the fields' `try_make`, which `make`, the
  setters' `debug_assert!`, the getters, and `fields` all call, so `read` would equal `none`.
- A bitflag root rejects `read` beside nested `integral = [valid = ..]`: its flags are constants built through
  `_or_panic`, so the callbacks run at compile time under every level.

## Consequences

- A non-`const` callback costs only the functions that run it.
- A `Within` target under `read` cannot check a source's table against its own validation, so a target with callbacks
  fails the proof where `stable` with a `const` callback would pass; that is the same outcome as `none`.
- `duration` accepts `read`, equal to `stable`: it has no callbacks.

## Rejected alternatives

- **Decide by what the callback is.** A proc macro cannot see whether a path names a `const fn`; ADR 0015's rule stays:
  constness follows the configuration, here whether there are callbacks.
- **A `Konsts` group for validating functions** gated by `read`. Every site that mixes reads and validation would list
  it beside its own group, and the "any stable group" rule of `Konst::enables` would need an exclusion; one predicate
  per family is simpler.
- **The name `reads`.** The level names a mode, like `stable`; `read` is shorter and reads as one.
