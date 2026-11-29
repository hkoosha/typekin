# ADR 0041: The accepted domain (`refine`)

- Status: Accepted (implemented)
- Date: 2026-11-29
- Related: `master@209290d:PLAN_1.md` §2 (Q38, answered: dependents see
  `domain`); `src/zz_lib.rs` (`ValidationCfg`: `refine`, `api_view`, `api_*`,
  `resolve`), `src/zz_domain_within.rs` (`check_refines`, `api_form`),
  `src/integral_within.rs` (`source_form`, `within_table`),
  `src/integral_proof.rs` (`Proving`, `on_api`, `proof_doc`, `prove`),
  `src/integral.rs` (`Maker::held`), `src/integral_cfg.rs` (float rejection),
  `examples/my_refine.rs`; ADR 0003 (closure proofs), ADR 0006 (domain
  language), ADR 0011 and ADR 0038 (storage), ADR 0024 (`Within`), ADR 0035
  (failure messages), ADR 0040 (`typekin` friends)

## Context

A type's `domain` does two jobs. It is what other types compile against: a
`Within` target's proof, a `typekin` friend's implied checks, a packed window's
fit proof, and the lossless conversions all read it. It is also what the type
accepts, which decides validation, closure proofs, and storage. A consumer who
wants a narrower accepted set (for storage, for proofs, or because the producer
of the values guarantees more) can only narrow `domain` itself, and every
dependent's proof then changes with it.

## Decision

- **Two domains.** `domain = SET` is the API domain. `refine = SET`, in the
  integral domain grammar of ADR 0006, is the accepted domain. Without `refine`
  the two are equal and nothing changes.

- **Subset rule.** `refine` must lie in `domain`, equal or proper, at every
  pointer width. Both resolve for the value type (`with = non_zero` folds into
  both), and expansion checks it with the shared `Form` subset check
  (`zz_domain_within::subset`, the check primitive `Within` sources use). A
  violation fails at the `refine` expression with a counterexample
  (`` `refine` is not within `domain`: 101 is outside `..=100` ``, a width
  suffix where it holds only at some widths); where either domain has no form
  (`count_ones`, a period above the limit) or the check exceeds its budget, a
  targeted `cannot prove` diagnostic names the reason.

- **Where each domain applies.**

  | Domain   | Decides                                                                                                                                                                                                                                         |
  |----------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
  | `domain` | the published `__TYPEKIN_WITHIN_V1_*` form and 8-bit table, the bounds of the lossless conversions (`Maker::held`), what `prove = [...]` checks, the "Cannot fail validation" doc lines                                                       |
  | `refine` | every ingress and result validation (`try_make`, `of`, parsing, Serde, literal macros, operators), failure messages, closure proofs that choose `_proven` or remove checks (`check_free`), `NonZero` inference, enum and narrow storage hulls, U1's assumed hull, `FIRST`, `next`, `successor_closed`, the target side of `Within` and `typekin` friends |

  In code, `ValidationCfg`'s accessors (`resolved`, `emit`, `form`,
  `domain_text`, `verdict`, the zero probes) describe the accepted domain;
  `api_view` and the `api_*` accessors (`api_resolved`, `api_form`, `api_emit`,
  `api_domain_text`) describe the API domain.

- **Dependents see `domain` (Q38).** It is a sound over-approximation of every
  value the type holds, so a `Within` target or a packed window proven against
  it stays proven, and narrowing `refine` never changes what a dependent
  compiles against. A target narrower than `domain` is refuted even when it
  holds `refine`.

- **`typekin` friends.** Source side: the published API domain; a conjunct of
  the target it implies is implied by the narrower held values too, so the skip
  is sound. Target side: the target's own accepted conjuncts, so a check
  `refine` adds is skipped only when the source's API domain implies it.

- **Conversions follow `domain`.** `into_*` and the lossless `try_into_*` are
  public functions; deciding them from `refine` would add or remove functions as
  `refine` narrows. `domain` bounds every held value, so this is sound, only
  less precise.

- **Doc lines and `prove` promise what dependents see.** An item's "Cannot fail
  validation" line appears only when its result is proven over the accepted
  domain (so it constructs through `_proven`) and over the API domain, and it
  names `domain`. `prove = [...]` checks the API domain and fails with its
  counterexample; whether a listed operation skips validation is the accepted
  domain's proof. The proof machinery asks the API domain through
  `Maker::on_api`, which selects `ValidationCfg::api_view` for the proofs it
  runs (memoized per domain).

- **Callbacks.** `valid` callbacks belong to `domain`; every value passes them
  in both domains, and they still block proofs and forms.

- **Sites.** `refine` is accepted wherever an integral `domain` is: the integral
  macro, every fixed-profile entry point, and bitflag's `integral = [..]` (whose
  value type validates, stores, and publishes as an integral does; its named
  values are `const` items, so a flag outside `refine` fails to compile).
  `refine` without `domain` is an error at `refine` (it narrows a `domain`; an
  unconstrained API domain would just be `domain` itself). Floats reject it
  ("narrow the float `domain` itself"), facets reject it as wrapper-wide, `text`
  rejects it (its domain is a set of literals), and `packed` reports it
  unsupported. A repeated `refine` is a duplicated argument.

- **The catch, documented in `src/lib.rs`.** Values `domain` admits but `refine`
  rejects are not accepted: `try_make` returns `Err`, `of` panics,
  deserialization fails. Storage follows `refine`, so narrowing it can change
  layout (`size_of::<Option<T>>()` once it excludes zero).

## Rejected alternatives

- **Dependents see `refine` (Q38's other option).** Dependents would prove more,
  but every narrowing or widening of `refine` would change their proofs, which
  is what a second domain exists to avoid.
- **`refine` without `domain` meaning "the whole type".** It would publish every
  raw value while accepting fewer, which is `domain` plus `Within` imprecision
  for no gain; an error is clearer.
- **Conversions follow `refine`.** Sound and more precise, but the set of
  generated functions would then depend on `refine`, a public-API change under a
  setting meant to leave the API alone.
- **Doc lines from the accepted proof alone.** They would document an operation
  as closed over `domain` (the text it names) when only `refine` makes it so,
  and they would appear and disappear as `refine` narrows.
- **`prove` against both domains.** `prove` states a promise to readers of the
  type's API; the accepted proof is an optimization that `refine` decides and
  needs no promise.
- **Float `refine`.** Float domains have no forms, so the subset check cannot
  run; narrowing a float `domain` directly costs nothing (floats have no
  `Within`, enum, or `NonZero` storage).

## Consequences

- The published constants, conversions, doc lines, and `prove` results of a type
  are a function of `domain` (and callbacks) alone.
- A wrong subset check would let `refine` admit values the published form omits,
  and a dependent's `_within` would then construct without validation from them:
  keep `check_refines` on the shared, differentially tested check.
- `master@209290d:PLAN_1.md` §2.3 item 7 (const-callable callbacks in `refine`)
  stays open as `PLAN_2.md` L1.

## Sources

- `master@209290d:PLAN_1.md` §2 (moved from `master@23254e2:PLAN_1.md` §3.8,
  L28, L30, Q38).
