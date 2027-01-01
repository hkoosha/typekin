---
type: domain
title: "Constness and nightly features"
description: "What konst selects, validation, float math, the nightly feature and Step."
sources:
  - resource: "typekin Konst rows and family constness checks; ADR 0010"
---
# Constness and nightly features

## Compiler baseline and requirements

- `konst` is a part of `integral`, the float macros, `bitflag`, `packed`, and `text`, on by default (`overlay = konst`,
  `without = konst`; ADR 0010). It counts for the whole declaration, including embedded types; `integral = [..]` of a
  bitflag rejects it in `overlay` and in `without`. With it, typekin makes every call `const` that the macro crate's inherited
  `rust-version` can evaluate in a constant, `funnel_shl` and `funnel_shr` included. Neither the build compiler nor the
  consumer manifest changes that set; raising `rust-version` may.
- With `typekin`'s Cargo feature `nightly`, `konst` also gives const traits and unstable const operations
  (`const_unsigned_bigint_helpers` for unsigned carry and borrow methods, `const_cmp` for `total_cmp`), and the nightly
  expansion mode (ADR 0041). Features are unified, so this reaches every such type of the build:
  each declaring crate needs Rust's feature gates, and a type whose callback or `parsed` is not const needs
  `without = konst`.
- `without = konst` opts out of configurable constness, not domain publication, proofs or named flag validation. Use it
  where a constant call would need a runtime callback or parser.
- The levels in code are `Konst::{None, Stable, Nightly}`; `Konst::default()` follows the feature, and `Konst::of` is the
  level for the part. Each family sets its level once, after `without`; generation reads the level, never the part. Each `KonstRow` says
  whether its `Konsts` requirement is met on stable or only on nightly. Alternative routes use `Konst::enables`;
  prerequisites of one route must all hold. Keep unsupported operations distinct from nightly-only ones. A text's
  owner decides what can be borrowed, moved or dropped: unvalidated `try_make` just moves the owner, while rejection
  may have to drop it.
- Typekin never drops `const` because of what validation calls; rustc reports a non-const call. A validating helper
  is `const` when a constant item consumes it (operators, friend construction, `Step`, `next`, or bitflag's named
  values); unvalidated constructors stay `const`,
  and so do unvalidated `make` and `try_make`, which call `or_panic` directly rather than through the `Make` friend.
  Keep stable use independent of nightly-only const support.

## Float math providers

- `math = core | std` selects float domain functions and the `float_math` API, and turns `float_math` on: `std` calls
  inherent methods; `core` calls `::core::fNN::math` (no_std, the caller's `core_float_math`) and is an error without the
  `nightly` feature. Without `math` there are only the functions of stable `core` and no `float_math`
  (`MathProvider::None`, which no `math` names). `rust-version` is 1.101.0; float constness (rounding family and `mul_add`
  const, `sqrt` and friends not) follows it.

## Nightly gates and Step

- The Cargo feature `nightly` permits every nightly-only item: const traits (above), the `step` overlay,
  `pattern_storage` (with the overlay `unsafe` too), and `math = core`. Except for const traits, each exists only where the
  declaration names it.
- The `step` overlay (a modifier like `checked`) emits unstable `Step` (`NumericFlag::Range`, `const` under
  `konst` and also available with `without = konst`), and nothing else does. `Cfg::settle_step` rejects it without
  the feature, beside a circular overlay, callbacks, or `checked` where a step can fail, and on floats;
  `Maker::plan_step` where the domain is not one interval at every pointer width. Over a domain, `forward_checked`
  validates (`None` past it), `forward_overflowing` clamps to the hull with the flag set (`Step`'s fold invariant), and
  `forward` fails as the overlay's arithmetic does (`saturating` clamps).

See [expansion modes](facets.md) for trait placement and [type defaults](backed-types.md#derived-and-checked-defaults) for const Default.
