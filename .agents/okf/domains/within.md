---
type: domain
title: "Published domains and friend proofs"
description: "Within, exact widening, Rescale and implied validation across wrappers."
sources:
  - resource: "typekin typekin-proof and integral and text friend emitters; ADRs 0025–0027"
---
# Published domains and friend proofs

## Within and domain publication

- `Within` friends (`_(Source) -> Within`, `domain::within`) construct without validation once a proof shows every
  source value in the target's domain. Every integral wrapper, fixed-overlay entry point, bitflag value type, and packed
  record implements `typekin::proof::IntKin`, a float wrapper `FloatKin` (ADR 0026), in every mode (ADR 0041): its
  `const DOMAIN` is an `IntDomain<Self>` (`FloatDomain<Self>`) built by `const fn` builders (`new(signed, bits)`,
  per-width `with_form` or `with_no_form` why it has none, an 8-bit `with_table`, `with_extremes`, `with_declaration`,
  and under `unsafe_code = allow` the `unsafe` `vouched()`), all of the API domain `domain`, never `refine`; no flag
  withdraws it. Generated code reads a source fully qualified, `<Src as ::typekin::proof::IntKin>::DOMAIN`
  (`{external_path}::proof` under `external_path`), so no import is needed and no user inherent item collides, and reads the raw
  value through `raw()`. A target proves each wrapper source in a constant that rustc evaluates by calling the engines
  of `typekin-proof` (`within::int_from_int`, `float_from_float`, `float_from_int`): the source's table against the
  target's own validation when both are const-callable, else the two forms with the shared subset check. Non-generic
  targets force it during `cargo check`, and so do generic ones whose proof names none of their parameters (a free
  `const _`; `Rescale` hulls alike); other generic ones force it in the friend's conversion, so where it is
  instantiated. Primitive sources are decided at expansion with the same engines. A friend that is no typekin type
  proves itself through one it converts into: `_(Foo) via Bar -> Within` converts with `Into<Bar>` and reads `Bar`'s raw
  value; `Bar`'s proof (wrapper or primitive) decides (ADR 0025). Forms must be exact: a source's holds every value it
  can hold (every raw value with a visible field), a target's only valid ones; keep the forms, the tables, and
  `contains` agreeing and the differential tests exhaustive. A source's domain counts only where it is vouched
  (`is_vouched()`): only the `unsafe` builder `vouched()` mints that, and `Self` in `const DOMAIN: IntDomain<Self>`
  binds it to the type, so no type can vouch in another's name (a hand-written `impl IntKin` is allowed; its vouched
  domain is its author's `unsafe` promise). Proven values from a vouched source construct through the carrier's
  `within`, which keeps a `debug_assert!`, so a wrong proof can break the domain invariant; an unvouched source's raw
  value is validated in the seal conversion (panicking with the target's ingress message), or, under `checked`, the
  proof constant rejects it ("published domain not vouched for"). A source without the trait does not compile. Floats
  (F1): a float target takes a float source of the same primitive kind whose `FloatForm` (sorted intervals as exact bit
  patterns, NaN and zero flags) lies in its own; lenses and `mul` without an exact form are opaque, with a reason. Exact
  widenings (F2): `f32 → f64` (every `f32`, ±0, ±inf, and NaN included, is an `f64`; the form widens exactly), and
  integer → float where every value the source can hold is exact (|v| ≤ 2^24 for `f32`, 2^53 for `f64`, or larger values
  provably multiples of a sufficient power of two from the form's residues; decided at expansion for primitives, from
  the published `IntDomain` form for wrappers; a refutation names the first inexact value). Typekin computes a float
  only where the conversion is exact: `f64 → f32` `Within` and `typekin` friends and float `Rescale` are targeted
  errors, and an integer target rejects a float source at the capability (F3).

## Rescale and rounding

- `Rescale` friends (`_(Source) -> Rescale`, ADR 0027) map the source's hull linearly onto the target's and construct
  through `_rescaled`, which keeps a `debug_assert!`. Both hulls must be one interval at every pointer width: the
  target's and a primitive source's are decided at expansion, a wrapper source's from its published domain in an
  associated constant rustc evaluates with `typekin-proof`'s `rescale` engine (forced like a `Within` proof). Rounding
  is the wrapper-wide `round` (`half_away` by default); the map is exact for every integer type up to `u128`/`i128` (a
  256-bit product where a span exceeds 64 bits). Floats have no `Rescale`: a float target or source is an error. A
  target with `refine`, callbacks, or holes is an error. An unvouched wrapper source's mapped value is clamped to the
  target's hull, so it never panics. `Rescale` grants no `Make`.

## Typekin friends

- Integral `typekin` friends (`friend = typekin _(Source) -> Make`, also with `Math` or `Bit`) take a typekin integral
  source and convert through its raw value (`raw()`, never `Into`): `Make` tests that the value fits the target's raw
  type before the `as`, then skips each conjunct of the target's validation that the source's published domain implies
  (hidden per-conjunct constants calling `typekin-proof`'s `implied` engine, whose table tier runs each callback only on
  values the conjuncts and earlier callbacks passed) and validates the rest; with `Rel`, `Math`, or `Bit` those
  constants also fail where the source can hold a value outside the target's raw type. With `via Bar` the friend
  converts into `Bar` with `Into` and reads `Bar`'s raw value and published domain. Float `typekin` friends skip what
  the source's `FloatDomain` implies, by the subset engines of `Within` (F5, from F1's and F2's sources). Text `typekin`
  friends (`-> Make` only, `Source` a typekin text type) convert through `Source::into_inner`, then to the target's
  owner (the private `TextOwnerInto`: moved for the same owner, else `From` or a copy through `&str`; an owned source of
  a `&'static str` target fails a `const` check on the owner of its `TextKin` domain), and skip the implied part of
  validation when every literal of the source's domain (`values()`) lies in the target's literal domain, or when the
  source's published length and characters (`length()`, `chars()`) or literals satisfy the target's declarative
  constraints (hidden constants evaluated by `cargo check`); `parsed` and `valid` callbacks are never implied and still
  run. A source with a visible field publishes no literals, every length, and every character. Implied checks are
  skipped only where the source's domain is vouched (`DOMAIN.is_vouched() && implied[n]`, ADR 0025); an unvouched source
  is fully validated.

Read [friend capabilities](friends.md), [numeric domains](numeric-domains.md) and [proof safety](../governance/proof-safety.md) together for these paths. For clamping constructors see [overlays](overlays.md).
