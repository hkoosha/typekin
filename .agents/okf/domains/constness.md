---
type: domain
title: "Constness and nightly features"
description: "Compiler milestones, validation, float math, nightly items and Step."
sources:
  - resource: "typekin Konst rows and family constness checks; ADR 0010"
---
# Constness and nightly features

## Compiler baseline and requirements

- `integral`, `float`, `bitflag`, `packed`, and `text` take one compiler baseline per declaration, including embedded
  types (ADR 0010). Omission selects the highest registered stable milestone supported by the macro crate's inherited
  `rust-version`, currently `stable_1_97`. An explicit milestone does not follow the MSRV, build compiler, consumer
  manifest or unified features. Register a new `stable_<major>_<minor>` only for a strict increase in usable constant
  calls, verified on that release. Keep bare `stable` for complete stable support.
- `none` opts out of configurable constness, not domain publication, proofs or named flag validation. Use it where a
  constant call would need a runtime callback or parser. `nightly` permits const traits and unstable const operations
  (`const_unsigned_bigint_helpers` for unsigned carry and borrow methods, `const_cmp` for `total_cmp`). It also selects
  the nightly facet mode when using the facet crate (ADR 0041). A milestone never selects a new mode.
- Each `KonstRow` names the first level supporting its `Konsts` requirement. Alternative routes use `Konst::enables`;
  prerequisites of one route must all hold. Keep unsupported operations distinct from nightly-only ones. A text's
  owner decides what can be borrowed, moved or dropped: unvalidated `try_make` just moves the owner, while rejection
  may have to drop it. Literal checking is independent of building an owned text.
- Typekin never drops `const` because of what validation calls; rustc reports a non-const call. A validating helper
  is `const` when a constant item consumes it (operators, friend construction, `Step`, `next`, or bitflag's named
  values); unvalidated constructors stay `const`,
  and so do unvalidated `make` and `try_make`, which call `_or_panic` directly rather than through the `Make` friend.
  Keep stable use independent of nightly-only const support.

## Float math providers

- `math = core | std` selects float domain functions and the `float_math` API: `std` calls inherent methods;
  `with = nightly` selects `::core::fNN::math` instead (no_std, `core_float_math`; `MathProvider::Nightly`, which no
  `math` names) and turns `float_math` on, and `math` beside it is an error. `rust-version` is 1.97, the oldest stable
  that compiles the default integral output; float constness (rounding family and `mul_add` const, `sqrt` and friends
  not) follows it.

## Nightly gates and Step

- `with = nightly` (ADR 0010) permits every nightly-only item that is no constness; `konst = nightly` stays separate.
  `funnel_shl`/`funnel_shr` (`core_bits`) require it (`Gate::Nightly`), and `konst = nightly` for constant calls.
  The `step` overlay (a modifier like
  `checked`; it needs `with = nightly`) emits unstable `Step` (the overlay-only flag `range`, even with `konst = none`),
  and nothing else does. `Cfg::settle_step` rejects it beside a circular overlay, callbacks, or `checked` where a step
  can fail, and on floats; `Maker::plan_step` where the accepted domain is not one interval at every pointer width. Over
  a domain, `forward_checked` validates (`None` past it), `forward_overflowing` clamps to the hull with the flag set
  (`Step`'s fold invariant), and `forward` fails as the overlay's arithmetic does (`saturating` clamps). It also selects
  `::core::fNN::math` for floats and permits `storage = pattern`.

See [expansion modes](facets.md) for trait placement and [type defaults](backed-types.md#derived-and-checked-defaults) for const Default.
