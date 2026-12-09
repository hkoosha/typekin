# ADR 0055: `saturating`, arithmetic that stops at the domain's bounds

- Status: Accepted; operator, counter, clamping, and `map` flags superseded by ADR 0068
- Date: 2026-12-02
- Related: `src/lib.rs` (`saturating`), `src/integral/profile.rs` (`ProfileKind::Saturating`, `Arithmetic::Saturating`,
  `Slots::uses`), `src/integral/cfg.rs` (`IntegralFlag::UNSATURATED`, `SATURATING_OFF`, `Cfg::settle_flags`,
  `Cfg::resolve_facets`), `src/integral/compute.rs` (`Maker::saturated`, `Maker::plan_saturation`,
  `Maker::step_or_panic`), `src/integral/items.rs` (`Maker::clamped_to_domain`, `clamp_statement`),
  `src/integral/proof.rs` (`Maker::has_proven`), `src/integral/maker.rs` (`Maker::saturation`, `Maker::constructor`);
  ADR 0036, ADR 0041, ADR 0049

## Context

A volume, a brightness, or a health bar is a quantity whose arithmetic should stop at the ends of its range: `90 + 20`
is the loudest volume, not a panic, an error, or a wrapped value. Consumers write
`try_make(a.raw().saturating_add( b.raw())).unwrap_or(MAX)` by hand, or `make_clamped` around the raw sum, and restate
the domain each time. The primitive's own `saturating_*` stops at the primitive's bounds, which a `1..=100` volume never
reaches; `Saturating<T>` storage stops there too and adds nothing over the primitive's methods.

## Decision

- **A profile**, `saturating`: a `ProfileKind::Saturating` row of `PROFILES` with its own arithmetic,
  `Arithmetic::Saturating`. It is accepted by `profile = saturating`, in facets (`facet = saturating { .. }`), and by
  the fixed-profile entry point `#[typekin::saturating(..)]`. It is linear: the counter flags (`first`, `fn_next`, …)
  follow the linear-profile rules, and `point` or `nominal` after it keep its arithmetic. Floats reject it, as they
  reject every profile but `int` and `point`.
- **What it computes** (`Maker::saturated`, the one writer, `Maker::compute`): the primitive's
  `saturating_add`/`sub`/`mul`/`div` (`saturating_neg` for `Neg`), then a clamp to the hull `lo..=hi` of the accepted
  domain (`refine` where given): `if raw < lo { lo } else if raw > hi { hi } else { raw }`. It is `const`, and the test
  of an end that is the raw type's own `MIN` or `MAX` is left out. Without a domain the hull is the primitive's range
  and only the `saturating_*` call is written. The hull is found per pointer width (`interval_hulls`, shared with
  `make_clamped` and `Rescale`), and widths whose ends differ get their own `#[cfg(target_pointer_width)]` clamp
  statement.
- **It is exact.** Let `x` be the exact result and `[a, b]` the primitive's range, which contains the hull `[lo, hi]`.
  `saturating_*` yields `clamp(x, a, b)`, and `clamp(clamp(x, a, b), lo, hi) = clamp(x, lo, hi)` because
  `a <= lo <= hi <= b`: the result is the exact result clamped into the domain, also where the primitive overflowed.
  `saturating_div` also covers signed `MIN / -1`.
- **No result fails validation.** The body says it cannot fail, so `translate` gives the plain form (`Self`, never a
  `Result`) at every `panic_at` level, and the result builds through `_proven`, which keeps its `debug_assert!`; a type
  with a saturating slot has `_proven` at every level (`Maker::has_proven`). The operator forms carry the "Cannot fail
  validation" doc line.
- **Division by zero** is the only failure: it fails as division does at each level (a panic at `anything` and
  `arithmetic`, `strict` testing first with its own message; no result at `overflow` and `nothing`, so those forms
  return the `Result`). A same-type divisor of a domain without zero at every width (and a private value field) cannot
  be zero: no test is written and the form stays plain at every level.
- **Requirements**, checked once the slots are known (`plan_saturation`): where a slot saturates and there is a domain,
  the accepted domain must be one interval at every pointer width, without `valid` callbacks. Otherwise expansion fails
  at the first callback, else at the domain (the `refine` set where given):
  `` `saturating` clamps into the domain, but the domain is not one interval `` (holes, `mul`),
  `` but the domain uses `count_ones` `` (a lens), `` but `valid = is_odd` is opaque ``.
- **Operators**: `+`, `-`, `*`, `/`, their assignments, and signed `Neg`. A clamped remainder or bit pattern means
  nothing, so the preset turns `%` and the bitwise operators and their assignments off (`UNSATURATED`) and an explicit
  `with` of one is an error at the flag (root or facet):
  `` `saturating` clamps results into the domain, which means nothing for a remainder; remove `with = math_rem` ``.
  Besides, the preset turns off what `sequential`'s does besides operators (`SATURATING_OFF`: comparison and math with
  the own primitive, `self_bit`, `bit_access`, `core_int`), which `with` re-enables. `Math` friends, the own primitive
  included, saturate the same way.
- **`checked_*` forms** keep `core`'s meaning, as for every profile: checked arithmetic, `None` on overflow, then
  validation, `None` for an invalid result. They exist where a result could fail before proofs: on a validated type, not
  on an unvalidated one, whose operators cannot fail (`with = checked_all` still asks for them).
- **`range`** (unvalidated types only) steps saturating as well: `Step::forward` stops at the raw type's `MAX`,
  `backward` at its `MIN`.
- `Within`, `Rescale`, storage (enum, narrow, niche), and `rt` are unchanged: under `with = rt` the operators stay
  generated, as under `sequential`.

### Limits

- Explicit `%` and bitwise flags are errors under `saturating`, while `counter` and `limit` let `with` re-enable the
  operators they turn off: those still compute with a defined arithmetic, a saturating remainder has none.
- Below `panic_at = anything`, assignment operators stay off (and an explicit one is an error), as for every profile,
  although a saturating `+=` cannot fail: `settle_panic_at` decides for the wrapper before the slots exist.
- `abs` is a `core_int` forward (off by default); re-enabled, it calls `abs` and validates as on every profile rather
  than saturating.
- A `/` that reports no result (`overflow`, `nothing`) builds through `_or_err`, which validates the clamped result
  again; the check is redundant, not wrong.

## Consequences

- `OpRef::StepOrPanic` carries the direction (`forward`), which the saturating step needs.
- `make_clamped` and the saturating clamp share `clamp_statement` and `hull_ends`.
- On the default enum storage, opt-levels 1, `s`, and `z` keep the storage's write test of the clamped result (LLVM does
  not carry the clamp's range through the `cmov`); from opt-level 2, and on primitive storage at every level, a
  saturating `+` or `*` is the hand-written `saturating_*` and clamp (`asm_case_saturating.rs`).
- Example `examples/my_saturating.rs`; its expansion `my_saturating_exp.rs` is a placeholder until the expansions are
  regenerated.

## Rejected alternatives

- **`Saturating<T>` storage**, as `wrapping` uses `Wrapping<T>`: it saturates at the primitive's bounds only, its
  operators are not `const`, and storage would add a rewritten field for nothing the clamp needs.
- **Clamping the exact result in a wider type**: `u128`/`i128` have none, and the primitive's saturation followed by the
  clamp is already exact.
- **Domains with holes**, saturating to the nearest valid value: "nearest" has no single answer between two intervals,
  and a lens or `mul` would need a search at run time.
- **A clamped `%` and bitwise operators**: a remainder or bit pattern outside the domain has no nearer valid value that
  means anything.
