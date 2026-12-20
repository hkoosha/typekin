---
type: domain
title: "Numeric domains"
description: "Integer sets, refinement, float membership and published extremes."
sources:
  - resource: "typekin domain syntax and resolution, validation views, ADRs 0002, 0004, 0006 and 0023"
---
# Numeric domains

## Integer set language

- The integral `domain` is a set expression (`(1..12 | 87..) & !{10} & !mul(3)`) with no comparisons and no arithmetic;
  its EBNF grammar, the source of truth, is the module doc of `domain/syntax.rs`. Typekin parses it untyped, resolves it
  where the value type is known (`integral::maker::ekran`, `ekran_with`, `bitflag::Maker::ekran`), rejects a constant
  outside its operand type at every pointer width (so any on a fixed-width type), folds `usize`/`isize` constants per
  pointer width, and normalizes without ever adding a comparison. Domains admitting every value or none are errors.
  NonZero storage is inferred only from exact zero membership of the resolved domain, so validated construction never
  reaches the zero test of `NonZeroX::new` (or the debug-build zero test before `new_unchecked`); keep that membership
  and the emitter on the same resolved tree. The `ilog2` lens folds into ranges of the value at typing (ADR 0002), so no
  resolved node carries it.

## Accepted and API domains

- `refine = SET` (integral, fixed-overlay entry points, bitflag's `integral = [..]`; it needs a `domain`) is the
  accepted domain, and `domain` is then the API domain (ADR 0006). Expansion checks that `refine` lies in `domain` at
  every pointer width with the shared `Form` subset check (`check_refines`) and fails with a counterexample.
  `refine = [domain = SET, valid = CALLBACKS]` adds callbacks only the accepted domain runs, after the root's (`SET`
  defaults to `domain`): its set may then reach outside `domain`, and a hidden constant rustc evaluates (non-generic:
  `cargo check`; generic: in each constructor) calls the accepted validation's callbacks on each such value
  (`refine_escapes`, at most 65536 per width), the root's first where validation is const and then `refine`'s, and fails
  with the first they all accept. `ValidationCfg`'s accessors (`callbacks` included) describe the accepted domain:
  validation, failure messages, closure proofs and `check_free`, storage, `FIRST`, `next`, and the domain's extremes
  follow it. `api_view` and the `api_*` accessors describe the API domain: the published domain, `Maker::held`,
  `prove`'s first check, and the "Cannot fail validation" doc lines follow it. Every proof query takes the view it
  proves over as an argument (`Proving::Accepted` or `Proving::Api`); there is no ambient selection.

## Float membership and totality

- Float domains use float constants (`fNN::MAX`, `fNN::consts::PI`, emitted through `::core`). Ranges, rosters, and
  multiples reject NaN; complement is taken within the type, so `!{0.5}` admits NaN. A domain that rejects NaN (decided
  at parse time, type-independently) makes the type NaN-free: only then, and only with a private value field, are `Eq`,
  `Ord`, and `Hash` generated; explicitly requesting them otherwise is an error. `Hash` hashes `to_bits()` and adds
  `+ 0.0` only when the domain admits both zeros. Float divisors must be exact decimals. With a private value field, a
  `core_float` query (`is_nan`, `is_normal`, …) returns a constant when every sign-and-`FpCategory` class the domain may
  admit gives the same answer; keep that analysis a sound over-approximation and keep the sampled soundness tests.

## Published extremes

- The domain's extremes (ADR 0023; no flag): `DOMAIN.min()` and `DOMAIN.max()` of the published domain, the smallest and
  largest valid value, on every integral and float wrapper (`nominal` and bitflag value types included) where they are
  found, and `DOMAIN.text()` (`ValidationCfg::domain_text()`) beside them where a domain is written, in every mode;
  there are no inherent `MIN`, `MAX`, or `DOMAIN` constants and no facet `Bounded` trait. They are built without
  validation like `FIRST` (integers from the `Within` form per pointer width, the raw type's extremes without a domain;
  floats from `ResolvedFloatDomain::extremes`: the next representable value at an exclusive bound, infinities at open
  ends and without a domain, `+0.0` over `-0.0`, never NaN), as one `facet::base::DomainConsts` that `with_extremes` is
  written from. Where they cannot be found (callbacks, no form, a float lens or `mul`, NaN only) all three are `None`,
  and nothing is an error: a consumer unwraps in a constant (`const { Port::DOMAIN.min().unwrap() }`) and fails there.
  `text()` never stands without `min()` and `max()`.

Apply these distinctions to [closure proofs](closure.md), [domain publication](within.md), [storage](storage.md) and [conversions](numeric-api.md).
