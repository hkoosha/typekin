# ADR 0041: The accepted domain (`refine`)

- Status: Accepted (implemented)
- Date: 2026-11-29
- Related: `src/zz_lib.rs` (`ValidationCfg`: `refine`, `api_view`, `api_*`,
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

- **Dependents see `domain`.** It is a sound over-approximation of every value
  the type holds, so a `Within` target or a packed window proven against it
  stays proven, and narrowing `refine` never changes what a dependent compiles
  against. A target narrower than `domain` is refuted even when it holds
  `refine`.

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

- **Dependents see `refine`.** Dependents would prove more, but every narrowing
  or widening of `refine` would change their proofs, which is what a second
  domain exists to avoid.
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
- `refine` takes a domain expression only: a `valid` callback cannot narrow the
  accepted domain, since expansion cannot check a callback against `domain`.
  (Superseded by the amendment below: rustc checks it in a constant.)

## Sources

- omp session 2026-11-29: the implementation, and the user's choice that
  dependents see `domain`.

## Amendment 2026-11-29: `valid` callbacks in `refine` (implemented)

Related: `src/zz_lib.rs` (`Refine`, `ValidationCfg::callbacks`,
`refine_callbacks`, `escapes`, `Site::Refine`), `src/zz_domain_within.rs`
(`refine_escapes`, `MAX_ESCAPES`, `Form::count`), `src/integral_within.rs`
(`make_refine_proof`, `refine_force`, `ekran_within`, `within_table`),
`src/integral.rs` (`Maker::construction_by`), `src/integral_cfg.rs`
(`IntegralName::RefineProof`), `examples/my_refine.rs`; ADR 0015 (constness),
ADR 0024 (`Within`), ADR 0035 (messages), ADR 0043 (`MIN`/`MAX`); PLAN.md L1.

### Context

A root `valid` callback belongs to both domains: it narrows what dependents see
too, and since typekin cannot evaluate it, the type publishes no `Within` form,
so no `Within` target can prove it. A consumer whose narrowing is a callback
(primes, a checksum digit) had to accept that, and `refine` could not help: the
subset check above runs at expansion, where a callback's results are unknown.
rustc can evaluate a const callback, as the `Within` table check (ADR 0024)
already relies on.

### Decision

- **Grammar.** `refine = [domain = SET, valid = CALLBACKS]`, a key list beside
  the existing `refine = SET`. It is parsed by the shared `parse_inner` at its
  own `Site::Refine` with the root's `domain` and `valid` parsers, so `SET` is
  the domain grammar and `CALLBACKS` is `PATH | [PATH, ...]`, each a
  `fn(Raw) -> bool` (a `-> Reason` is rejected as at the root). `domain` is
  optional and defaults to the root's `domain`; `valid` is required:
  `refine = [domain = SET]` (or `[]`) is an error at the brackets asking for
  `refine = SET`, so each meaning has one spelling. Any other key is an error at
  the key (`` `refine = [..]` takes `domain` and `valid`, not `with` ``), and a
  repeated one is a duplicated argument. Everything else about `refine` applies
  to both forms: it needs a root `domain` (even with callbacks alone: an
  unconstrained API domain publishes every raw value, as the rejected
  alternative above explains), floats reject it at the brackets, facets, `text`,
  and `packed` at the key, and bitflag's `integral = [..]` takes it.
  - Deviation from PLAN.md's sketches (`refine = [SET, valid = cb]`,
    `refine = SET & valid(cb)`): no list of the configuration grammar mixes a
    positional item with keys, and an atom `valid(cb)` would bring callbacks
    into the shared domain grammar (`zz_domain.rs`), where `|`, `!`, lenses, and
    float domains would each need a rule against them. The key list reuses the
    root's keys verbatim and reads as the validation it is.

- **Two validations.** The accepted validation is the `refine` set (else
  `domain`), then the root's callbacks, then `refine`'s, in declaration order;
  the API validation is `domain`, then the root's callbacks.
  `ValidationCfg::callbacks` holds the accepted list, so every accessor keeps
  describing the accepted domain, and `api_view` holds the root's callbacks
  alone.

- **The subset proof.** Without `refine` callbacks nothing changes: the set must
  lie in `domain`, checked at expansion. With them, the set may reach outside
  `domain` where the callbacks reject every value there:
  - Expansion computes, per pointer width, the values the set admits outside
    `domain` (`refine_escapes`): the resolved trees `SET & !domain`, sampled
    into an exact form by the machinery and limits every form uses. Where none
    exist at any width (callbacks alone, or a set inside `domain`) there is
    nothing to prove and no constant.
  - Otherwise the inherent impl gets a hidden constant,
    `__TYPEKIN_REFINE_PROOF`, that walks those values at the pointer width
    compiled for (pieces of the form, `wrapping_add` by its modulus) and calls
    `refine`'s callbacks on each; the first value they all accept fails
    evaluation in ADR 0035's format, the type's name, a static verdict, the
    value:
    `Wide: refine not within domain: value not in ..=100 accepted by is_even: 102`.
    It reuses the `Within` message helper (`__typekin_within_refute`), so
    `ekran_within` emits the helpers for it too.
  - Only `refine`'s callbacks run there. That suffices: every accepted value
    lies in the set and passes them, so one outside `domain` would be a value
    they accept, and the root's callbacks are part of both validations. It also
    keeps a root callback free of the new const requirement; a root callback
    that is meant to reject those values belongs in `refine`.
  - At most `MAX_ESCAPES` (65 536) values per pointer width, PLAN.md's bound;
    more is an error at the set
    (`` `refine` admits 65537 values outside `domain`, above the limit of 65536 that its `valid` callbacks are checked on; narrow the `refine` set ``,
    with a width suffix where it holds only at some widths), and values without
    a form (`count_ones`, a combined period above 1024, too many pieces) fail
    with `check_refines`'s `cannot prove` wording. Measured on the development
    machine: 65 536 values through a trial-division primality callback evaluate
    in about 1.6 s of `cargo check`, with no `long_running_const_eval` lint.
  - A non-generic type forces the constant during `cargo check`
    (`const _: () = <T>::__TYPEKIN_REFINE_PROOF;`, beside the `Within` proofs).
    A generic type forces it in every constructor (`Maker::construction_by`, the
    one writer of validated construction), so rustc evaluates it where a
    constructor is instantiated: `cargo build` reports it, `cargo check` does
    not, as for a generic `Within` target. A generic type that never constructs
    a value holds none outside `domain`.

- **Constness.** Where the proof exists it calls `refine`'s callbacks in a
  constant, so they must be `const fn` whatever `konst` says; a non-const one is
  rustc's error (`cannot call non-const function ... in constants`), since
  typekin cannot see a callback's constness (ADR 0015: rustc reports non-const
  calls). Without values outside `domain` there is no constant, and
  `konst = none` takes non-const callbacks as before.

- **What `refine`'s callbacks change**, beside ADR 0041's table:

  | Concern                                       | With `refine`'s callbacks                                                                                                                       |
  |-----------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------|
  | validation, `try_make`, `of`, Serde, literals | the accepted validation, `refine`'s callbacks last                                                                                              |
  | failure messages                              | `not in {set} or rejected by {root's, refine's}` (`Prime: value not in 2..=100 or rejected by is_prime`)                                         |
  | closure proofs, `check_free`, `Neg`, `next`   | blocked, as any callback blocks them; no "Cannot fail validation" lines                                                                          |
  | storage (`NonZero`, enum, narrow, U1 hull)    | the `refine` set alone; callbacks are opaque to it                                                                                              |
  | `FIRST`, `MIN`, `MAX`, `DOMAIN`               | an error as for root callbacks (ADR 0043): `without = first`, `without = domain_consts`                                                         |
  | published `Within` constants, `held`          | the API validation: `refine`'s callbacks never make the form opaque, and the 8-bit table runs the root's callbacks only, so it is published even where `refine`'s are not const-callable |
  | `Within` target, `typekin` friend target      | the accepted validation: the form is opaque (the 8-bit table tier or `cannot prove`), and `refine`'s callbacks are implied checks like the root's |
  | `prove = [...]`                               | the API domain, so `refine`'s callbacks never fail it; they only keep the operation validated                                                    |
  | `enforcement = lax`                           | the proof still runs; validation is debug-only as before                                                                                        |
  | `Default`                                     | the callback rules (`with = default_or_panic`)                                                                                                  |

- **Bitflag value types** prove in their integral impls, which hold all their
  validated constructors.

### Rejected alternatives

- **All accepted callbacks in the proof** (the root's too). Slightly more
  precise, but a non-const root `valid` would then break the build of a type
  that only added a `refine` callback, and a root callback rejecting values
  outside `domain` is a `refine` callback in all but name.
- **A proof beyond enumeration** (sampling, intervals of callback results).
  Callbacks are opaque functions; only calling them decides, and the 8-bit table
  of ADR 0024 is the same enumeration over a smaller set.
- **No bound, or rustc's lint as the bound.** A wide set would then surface as a
  slow `cargo check` or a lint inside generated code instead of a targeted error
  at the set.
- **Rejecting callbacks whose set reaches outside `domain`.** It would make the
  set and the callbacks two narrowings that must each hold alone, and the common
  case (a simple set whose stray values the callback already rejects) would need
  a domain expression repeating the callback's work.
- **Generic types rejected, or proven only through their published constants.**
  Rejection narrows the feature; the published constants are read only by
  dependents, while every value enters through a constructor.

### Consequences

- A callback can narrow what a type accepts while `Within` targets keep proving
  it, which a root `valid` prevents.
- A wrong escape set would let a value outside `domain` be accepted and break
  dependents' `_within` constructions: `refine_escapes` reuses the sampled
  forms, its own differential tests compare it with `contains` at every 8-bit
  value, and the e2e and fixture tests cover a set at the limit, negative
  values, and a generic type.
- `ValidationCfg::callbacks` now means the accepted validation's callbacks; a
  reader that wants the API's asks `api_view`.
- `examples/my_refine_exp.rs` is stale until regenerated.
