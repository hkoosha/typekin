# ADR 0006: The accepted domain (`refine`)

- Status: Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-10; 2026-12-15: the proof view is an argument, `Maker::on_api` removed)
- Related: `typekin-macros/src/zmachinery/zz_lib.rs` (`ValidationCfg`: `refine`, `callbacks`, `resolve`, `api_view`,
  `api_resolved`, `api_emit`, `api_domain_text`, `refine_callbacks`, `escapes`; `Refine`, `Site::Refine`),
  `typekin-macros/src/domain/within.rs` (`subset`, `check_refines`, `refine_escapes`, `MAX_ESCAPES`, `api_form`),
  `typekin-macros/src/integral/within.rs` (`source_form`, `within_table`, `make_refine_proof`, `refine_force`,
  `ekran_within`), `typekin-macros/src/integral/proof.rs` (`Proving`, `proof_doc`, `check_prove`),
  `typekin-macros/src/integral/maker.rs` (`Maker::held`, `Maker::construction_by`), `typekin-macros/src/integral/cfg.rs`
  (float rejection), `typekin-macros/src/integral/flags.rs` (`IntegralName::RefineProof`),
  `typekin-macros/examples/my_refine.rs`, `typekin-macros/src/ztests/unit/t_refine.rs`,
  `typekin-macros/src/ztests/e2e/test_refine.rs`; ADR 0002 (domain language), ADR 0005 (closure proofs), ADR 0007
  (messages), ADR 0010 (constness), ADR 0012 (storage), ADR 0014 (`FIRST`, `next`), ADR 0018 (conversions), ADR 0023
  (`MIN`/`MAX`/`DOMAIN`), ADR 0025 (`typekin` friends), ADR 0026 (`Within`), ADR 0029 (packed)

## Context

A type's `domain` does two jobs. It is what other types compile against: a `Within` target's proof, a `typekin` friend's
implied checks, a packed window's fit proof, and the lossless conversions all read it. It is also what the type accepts,
which decides validation, closure proofs, and storage. A consumer who wants a narrower accepted set (for storage, for
proofs, or because the producer of the values guarantees more) could only narrow `domain` itself, and every dependent's
proof would then change with it. A consumer whose narrowing is a callback (primes, a checksum digit) is worse off: a
root `valid` callback belongs to what dependents see too, and since typekin cannot evaluate it, the type publishes no
`Within` form, so no `Within` target can prove it.

## Decision

### Two domains

- `domain = SET` is the **API domain**. `refine` is the **accepted domain**, in one of two spellings:
  - `refine = SET`, in the integral domain grammar of ADR 0002 (same parser and resolution);
  - `refine = [domain = SET, valid = CALLBACKS]`, the root's own keys at `Site::Refine`: `SET` is the domain grammar and
    defaults to the root's `domain`; `CALLBACKS` is `PATH | [PATH, ...]`, each a `fn(Raw) -> bool` (a `-> Reason` is
    rejected as at the root), and is required.
- Without `refine` the two are equal and nothing changes.
- Each meaning has one spelling: `refine = [domain = SET]` (or `[]`) is an error at the brackets
  (`` `refine = [..]` adds `valid` callbacks; narrow the set alone with `refine = SET` ``); any other key is an error at
  the key (`` `refine = [..]` takes `domain` and `valid`, not `with` ``); a repeated key or a repeated `refine` is a
  duplicated argument.
- **Two validations.** The accepted validation is the `refine` set (else `domain`), then the root's callbacks, then
  `refine`'s, in declaration order; the API validation is `domain`, then the root's callbacks. `valid` callbacks of the
  root belong to both.

### The subset rule

- The `refine` set must lie in `domain`, equal or proper, at every pointer width, unless `refine`'s callbacks reject the
  values outside. Both domains resolve for the value type.
- Without `refine` callbacks, expansion checks the subset with the shared `Form` subset check (`check_refines` over
  `subset`, the primitive `Within` sources use; written evidence in ADR 0005, E9-E11). A violation fails at the `refine`
  expression with a counterexample (`` `refine` is not within `domain`: 101 is outside `..=100` ``, a width suffix where
  it holds only at some widths); where either domain has no form (`count_ones`, a period above the limit) or the check
  exceeds its budget, a `` cannot prove `refine` within `domain`: … `` diagnostic names the reason. A `refine` that
  admits every value or none is an error on its own too.
- With `refine` callbacks, the set may reach outside `domain` where the callbacks reject every value there:
  - Expansion computes, per pointer width, the values the set admits outside `domain` (`refine_escapes`): the resolved
    trees `SET & !domain`, sampled into an exact form by the machinery and limits every form uses. Where none exist at
    any width (callbacks alone, or a set inside `domain`) there is nothing to prove and no constant.
  - Otherwise the inherent impl gets a hidden constant, `__TYPEKIN_REFINE_PROOF`, that walks those values at the pointer
    width compiled for (pieces of the form, `wrapping_add` by its modulus) and calls the accepted validation's callbacks
    on each, in its order: the root's, then `refine`'s; the first value they all accept fails evaluation in ADR 0007's
    format: `Wide: refine not within domain: value not in ..=100 accepted by is_even: 102`. It reuses the `Within`
    message helper (`__typekin_within_refute`), so `ekran_within` emits the helpers for it too.
  - The root's callbacks run there only where validation runs in const items (`Maker::validation_konst`: `try_make` or a
    validating helper is `const`), so that they are `const fn` already; otherwise `refine`'s run alone. That still
    suffices, only less precisely: every accepted value lies in the set and passes `refine`'s callbacks, so one outside
    `domain` would be a value they accept. With the root's, a configuration whose root callback rejects every value
    outside `domain` (`valid = at_most_fifty` beside `refine = [domain = ..=200, valid = is_even]`) compiles, as its
    validation accepts nothing there.
  - At most `MAX_ESCAPES` (65 536) values per pointer width; more is an error at the set
    (`` `refine` admits 65537 values outside `domain`, above the limit of 65536 that its `valid` callbacks are checked on; narrow the `refine` set ``,
    with a width suffix where it holds only at some widths); values without a form (`count_ones`, a combined period
    above 1024, too many pieces) fail with `check_refines`'s `cannot prove` wording.
  - A non-generic type forces the constant during `cargo check` (`const _: () = <T>::__TYPEKIN_REFINE_PROOF;`, beside
    the `Within` proofs). A generic type forces it in every constructor (`Maker::construction_by`, the one writer of
    validated construction), so rustc evaluates it where a constructor is instantiated: `cargo build` reports it,
    `cargo check` does not, as for a generic `Within` target. A generic type that never constructs a value holds none
    outside `domain`.
  - Where the constant exists it calls `refine`'s callbacks, so they must be `const fn` whatever `konst` says; a
    non-const one is rustc's error (`cannot call non-const function ... in constants`), since typekin cannot see a
    callback's constness (ADR 0010). Without values outside `domain` there is no constant, and `konst = none` takes
    non-const callbacks.
  - Bitflag value types prove in their integral impls, which hold all their validated constructors.

### Where each domain applies

+----------+-----------------------------------------------------------------------------------------------------------+
| Domain   | Decides                                                                                                   |
+==========+===========================================================================================================+
| `domain` | the published `WITHIN_*` items and 8-bit table (ADR 0026), the bounds of the lossless conversions         |
|          | (`Maker::held`, ADR 0018), what `prove = [...]` promises, the "Cannot fail validation" doc lines          |
+----------+-----------------------------------------------------------------------------------------------------------+
| `refine` | every ingress and result validation (`try_make`, `of`, parsing, Serde, literal macros, operators),        |
|          | failure messages, closure proofs that choose `_proven` or remove checks (`check_free`, ADR 0005),         |
|          | `NonZero` inference, enum and narrow storage hulls (ADR 0012), U1's assumed hull (ADR 0011), `FIRST`,     |
|          | `next`, `successor_closed` (ADR 0014), `MIN`, `MAX`, `DOMAIN` (ADR 0023), the target side of `Within` and |
|          | `typekin` friends                                                                                         |
+----------+-----------------------------------------------------------------------------------------------------------+

In code, `ValidationCfg`'s accessors describe the accepted domain; `api_view` and the `api_*` accessors describe the API
domain.

- **Dependents see `domain`.** It is a sound over-approximation of every value the type holds, so a `Within` target or a
  packed window proven against it stays proven, and narrowing `refine` never changes what a dependent compiles against.
  A target narrower than `domain` is refuted even when it holds `refine`.
- **`typekin` friends** read the source's API domain and the target's accepted checks (ADR 0025).
- **Conversions follow `domain`.** `into_*` and the lossless `try_into_*` are public functions; deciding them from
  `refine` would add or remove functions as `refine` narrows. `domain` bounds every held value, so this is sound, only
  less precise.
- **Doc lines and `prove` promise what dependents see.** An item's "Cannot fail validation" line appears only when its
  result is proven over both the accepted and API domains. It refers to the type's domain. `prove = [...]` asserts both:
  it checks the API domain and fails with its counterexample, then requires what the emitters decide for the slot or
  forward it names (`slot_proven`, `core_fwd_closed`, over the accepted domain) and fails with the accepted domain's
  counterexample where they still validate (`` `Pct / Pct` is not closed: 1 / 2 = 0 is outside `1..=100` `` under
  `refine = 1..=100`). Every proof query takes the view it proves over (`Proving::Accepted` or `Proving::Api`, which
  reads `ValidationCfg::api_view`) as an argument, and the proof memo keys on it.

What `refine`'s callbacks change, beside the table above:

+----------------------------+----------------------------------------------------------------------------------------+
| Concern                    | With `refine`'s callbacks                                                              |
+============================+========================================================================================+
| validation, `try_make`,    | the accepted validation, `refine`'s callbacks last                                     |
| `of`, Serde, literals      |                                                                                        |
+----------------------------+----------------------------------------------------------------------------------------+
| failure messages           | `not in {set} or rejected by {root's, refine's}`                                       |
|                            | (`Prime: value not in 2..=100 or rejected by is_prime`)                                |
+----------------------------+----------------------------------------------------------------------------------------+
| closure proofs,            | blocked, as any callback blocks them; no "Cannot fail validation" lines                |
| `check_free`, `Neg`,       |                                                                                        |
| `next`                     |                                                                                        |
+----------------------------+----------------------------------------------------------------------------------------+
| storage (`NonZero`, enum,  | the `refine` set alone; callbacks are opaque to it                                     |
| narrow, U1 hull)           |                                                                                        |
+----------------------------+----------------------------------------------------------------------------------------+
| `FIRST`, the domain's      | an error as for root callbacks (ADR 0023): the `counter` overlay cannot find `FIRST`;  |
| extremes and text          | the domain's `min()`, `max()`, `text()` are `None` (2026-12-17, not yet implemented;   |
|                            | until then inherent `MIN`/`MAX` needed `without = domain_consts`)                      |
+----------------------------+----------------------------------------------------------------------------------------+
| published `Within` items,  | the API validation: the form stays published, and the 8-bit table runs the root's      |
| `held`                     | callbacks only, so it is published even where `refine`'s are not const-callable        |
+----------------------------+----------------------------------------------------------------------------------------+
| `Within` target, `typekin` | the accepted validation: the form is opaque (the 8-bit table tier or `cannot prove`),  |
| friend target              | and `refine`'s callbacks are implied checks like the root's                            |
+----------------------------+----------------------------------------------------------------------------------------+
| `prove = [...]`            | an error, as root callbacks are: the operation stays validated                         |
|                            | (`` `prove` needs an interval domain; `refine`'s `valid` callbacks are opaque ... ``)  |
+----------------------------+----------------------------------------------------------------------------------------+
| `Default`                  | the callback rules (`with = default_or_panic`)                                         |
+----------------------------+----------------------------------------------------------------------------------------+

### Sites

- `refine` is accepted wherever an integral `domain` is: the integral macro, every fixed-overlay entry point, and
  bitflag's `integral = [..]` (whose value type validates, stores, and publishes as an integral does; its named values
  are `const` items, so a flag outside `refine` fails to compile).
- `refine` without `domain` is an error at `refine`
  (`` `refine` narrows a `domain`; declare the `domain` it narrows beside it ``), even with callbacks alone.
- Floats reject it (`` `refine` requires an integer type; narrow the float `domain` itself ``), `text` rejects it
  (`` `text` does not support `refine`; its `domain` is a set of literals ``), and `packed` names it as a key it does
  not take.
- It is checked before callbacks, as `domain` is (ADR 0002). Failure messages show the accepted domain as written. The
  type's documentation may shorten it to an equivalent expression (ADR 0012).

### The catch

Values `domain` admits but `refine` rejects are not accepted: `try_make` returns `Err`, `of` panics, deserialization
fails. Storage follows `refine`, so narrowing it can change layout (`size_of::<Option<T>>()` once it excludes zero).
This is documented in `typekin-macros/src/lib.rs`.

``` rust
#[typekin::integral(domain = ..=100, refine = 1..=100)]
pub struct Score(u8); // dependents see `..=100`; `Score::try_make(0)` is `Err(0)`
```

## Evidence

- On the development machine, 65 536 values through a trial-division primality callback evaluate in about 1.6 s of
  `cargo check`, with no `long_running_const_eval` lint; hence the `MAX_ESCAPES` bound.
- `refine_escapes` reuses the sampled forms, and its differential tests compare it with `contains` at every 8-bit value;
  the e2e and fixture tests cover a set at the limit, negative values, and a generic type.

## Rejected alternatives

- **Dependents see `refine`.** Dependents would prove more, but every narrowing or widening of `refine` would change
  their proofs, which is what a second domain exists to avoid.
- **`refine` without `domain` meaning "the whole type".** It would publish every raw value while accepting fewer, which
  is `domain` plus `Within` imprecision for no gain; an error is clearer.
- **Conversions follow `refine`.** Sound and more precise, but the set of generated functions would then depend on
  `refine`, a public-API change under a setting meant to leave the API alone.
- **Doc lines from the accepted proof alone.** They would document an operation as closed over `domain` (the text it
  names) when only `refine` makes it so, and they would appear and disappear as `refine` narrows.
- **`prove` against the API domain alone.** `prove` would then pass for an operation that still validates every result
  (`int(domain = ..=100, refine = 1..=100, prove = [div])`): a promise that the generated code does not keep.
- **Float `refine`.** Float domains have no forms, so the subset check cannot run; narrowing a float `domain` directly
  costs nothing (floats have no `Within`, enum, or `NonZero` storage).
- **`refine` as a domain expression only.** A callback could not narrow the accepted domain, since expansion cannot
  check a callback against `domain`; rustc can, in a constant, as the `Within` table check already relies on.
- **`refine = [SET, valid = cb]` or `refine = SET & valid(cb)`.** No list of the configuration grammar mixes a
  positional item with keys, and an atom `valid(cb)` would bring callbacks into the shared domain grammar, where `|`,
  `!`, lenses, and float domains would each need a rule against them. The key list reuses the root's keys verbatim and
  reads as the validation it is.
- **All accepted callbacks in the proof, whatever `konst` says.** A non-const root `valid` would then break the build of
  a type that only added a `refine` callback; where validation is const the root's callbacks are `const fn` already.
- **A proof beyond enumeration** (sampling, intervals of callback results). Callbacks are opaque functions; only calling
  them decides, and the 8-bit table of ADR 0026 is the same enumeration over a smaller set.
- **No bound, or rustc's lint as the bound.** A wide set would then surface as a slow `cargo check` or a lint inside
  generated code instead of a targeted error at the set.
- **Rejecting callbacks whose set reaches outside `domain`.** It would make the set and the callbacks two narrowings
  that must each hold alone, and the common case (a simple set whose stray values the callback already rejects) would
  need a domain expression repeating the callback's work.
- **Generic types rejected, or proven only through their published constants.** Rejection narrows the feature; the
  published constants are read only by dependents, while every value enters through a constructor.

## Consequences

- The published constants (`WITHIN_*`), conversions, and doc lines of a type are a function of `domain` and the root's
  callbacks alone; `prove` also asks the accepted domain.
- A callback can narrow what a type accepts while `Within` targets keep proving it, which a root `valid` prevents.
- A wrong subset check or a wrong escape set would let `refine` admit values the published form omits, and a dependent's
  `_within` would then construct without validation from them: keep `check_refines` on the shared, differentially tested
  check, and `refine_escapes` on the sampled forms.
- `ValidationCfg::callbacks` means the accepted validation's callbacks; a reader that wants the API's asks `api_view`.
