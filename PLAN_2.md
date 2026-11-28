# PLAN_2: one operation model for code generation (what is left)

Status (2026-11-28): applied on 2026-11-09, before PLAN_1.md. ADR 0033 records
what landed: the five stages, the row tables, decisions D0.1-D0.8, the rules,
and what stays unabstracted on purpose. This file keeps only the parts that have
no subject until PLAN_1.md is implemented, each under its original label (ADR
0033 and ADR 0034 cite them), plus the future work of D0.7.

This plan (then `PLAN_0.md`) was written against an earlier draft of PLAN_1.md
(`checks_level`, `panic`, `pedantic`, `try_` forms). The items below use
PLAN_1.md's current names: `enforcement = lax | invariant | strict` beside
`panic_at` (L44: `enforcement` decides who checks and when, `panic_at` which
failures become `Result`), and checked forms named as in core, `checked_op()`
(L42).

## 1. Left for PLAN_1.md

Each part already has its owner in the source. It lands inside the PLAN_1.md
phase that gives it a subject, under ADR 0033's rules: a concept is a row, an
enum with one name table, or one emitter, and no level, proof, or storage branch
lives outside its owner.

### W1-W3. Names and wrapper-wide keys

- The `enforcement` and `unsafe_code` value enums are `Named` rows, parsed with
  `parse_choice`.
- `WrapperWide` gains both keys: a `Key` row, a field, and a `parse_attr` arm
  each. `embed` forwards `enforcement` to bitflag's nested value type (L23).
- `rejection` rows, reported at the key: the nested value type rejects its own
  `enforcement` (L23); facets reject both keys (R3); text rejects `enforcement`
  until PLAN_1.md's Phase 10. Packed accepts both as no-ops (L23).
- `WrapperWide::validate()` holds the rules across keys: `lax` beside
  `panic_at` below `anything` is an error (R12); `lax` with
  `unsafe_code = allow` is an error (R11); floats reject `unsafe_code` (Q27); on
  floats, `strict` acts as `invariant` (L23).

### W4. Profile table

- The proof policy per profile and `enforcement` value (R7) is a function of
  the `ProfileSpec` row and the value.

### W5, W7. Operation rows

- `OpSpec` gains the columns PLAN_1.md adds per operator: its check-first form
  (§3.4).
- `CoreFwd::panics` (today `Never | Arithmetic`) becomes PLAN_1.md §3.4 as data:
  `Never | Twin(FnName) | RhsNonZero | AmountBelowBits(..)`, with the failure
  class `panic_at` reports it under.
- `CoreFwd` gains a `forms` column: the regular form, the checked form, or both
  (L43, `checked_all`).

### W6. Slots

- Wrappers without facets dispatch through `{Op}Rhs` too, built from the slot
  list that already describes both paths (PLAN_1.md Phase 2). The helper layer
  and the second generated operator shape go with it (L16). `Neg`, `Not` and
  raw shift amounts keep their own impl, with the body inline.
- No `_op` helper under another name: `AddAssign<T>` forwards to the `{Op}Rhs`
  impl.

### W8. `compute()`

- `Maker::compute` gains the `lax` guard on `sequential`'s overflow check, the
  `strict` prechecks for every failure class that still panics at the wrapper's
  `panic_at` (read from the `OpSpec` and `CoreFwd` columns and `OpKind`; the
  reported classes already go through `checked()`), `Step::forward` and
  `backward` (R13), the proven forms of PLAN_1.md §4.1, and U3/U4.
- Check that every form reaches it (operators, `Neg`, `Not`, shifts, `Step`,
  `core_int` and float forwards, bitflag's enum forwarding), and that no level
  or proof branch lives anywhere else.

### W9. `translate()`

- `integral_cfg::translate(fails, panic_at, fixed_output)` stays as it is:
  `enforcement` does not enter it (L44). It already applies R8 to assignments;
  `Step`'s `forward` and `backward` join it (R13).

### W10. Construction and storage

- The `lax` guard is a `Check` passed to `Maker::construction`, like the
  proofs' `Check::DebugOnly`.
- A friend with a typekin domain passes the conjuncts its domain implies; each
  is emitted as `IMPLIED || check(raw)` (Q31).
- `Base::Enum` for enum storage: writes (`storage_expression`) carry the hull
  test, U2 and U5; reads (`extract`) carry U1, which asserts only the facts of
  pure conjuncts. ADR 0034's niche storage is another `Base` arm.

### W11. Removal keys

- Removals stay keyed by `(Form, FnName)`. W11 assumed `try_` forms, keyed
  `(Try, name)`. Under L42, decide whether the operators' checked forms
  (`checked_bitor`, `checked_not`, …) are a `Form` of the operation or plain
  `FnName`s. Either way, no name is listed twice. Today's `checked_*` forwards
  keep their names.

### W12. Value sets

- `ResolvedDomain::hull(width)` and `same_hull()`, for enum storage (the same
  hull at every width, PLAN_1.md §4.4), U1's facts, and the §4.1 obligations.
- `IntervalSet` stays out of `zz_domain_within_const.rs`, which is emitted
  verbatim.

### D0.5. Bitflag value-type storage

Bitflag already constructs through `StoragePlan`, and its value types keep
primitive storage. Once enum storage exists:

- it needs `with = enum_storage` in the nested `integral = [..]`, which then
  accepts the flag; the same holds for ADR 0034's niche storage;
- tests: a value type with a small restricted domain keeps primitive storage by
  default (`Option<Value>` is larger than `Value`) and gets the niche with the
  flag; a value type whose domain is the whole type never gets enum storage;
- ADR 0009 records it.

## 2. Future work: wider closure eligibility (D0.7)

Today a closure proof is attempted only when the domain normalizes to plain
intervals on the value (`intervals()`, `src/zz_domain_closure.rs:374-386`).
`..=10 & !{5}` and shapes with lens atoms are "ineligible", although their exact
value set is still a union of intervals.

**Change.** Feed closure the exact per-width set from
`ResolvedDomain::values(width)` wherever its `Form` has modulus 1.

**Prerequisite:** formal evidence (PLAN_1.md's Phase 5) for the conversion from
`Form` to intervals, as for the hull rules. Without it, these sets stay "not
proven".

**What changes:**

- **Generated code.** More operators construct through `_proven` (no validation
  in release builds; the `debug_assert!` stays) and carry the "Cannot fail
  validation" doc line. Values, layout and ABI do not change.
- **`prove = [...]`.** Lists that fail today ("not eligible") may succeed, and
  the `prove` diagnostics change.
- **API.** No signature depends on a proof (PLAN_1.md L29, L44), so the API
  changes only through `prove` lists that now succeed.
- **Cost.** `Form` is computed per width under `MAX_EVALUATIONS`, and holes add
  intervals to PLAN_1.md's §4.3 budget.

**Work:**

1. `ResolvedDomain::closure` takes its intervals from `values(width)` when
   `intervals()` finds the domain ineligible.
2. Count the extra intervals against the §4.3 budget.
3. Tests:
    - `src/unit`: extend the exhaustive 8-bit soundness sweeps
      (`src/unit/t_domain_closure.rs`) to `Ne` atoms and lens atoms whose `Form`
      has modulus 1;
    - `src/unit`: expansion tokens for a wide type whose domain becomes
      eligible;
    - e2e: a `prove = [...]` list that fails today now expands, and an operation
      that is still not closed keeps failing with its counterexample.
4. Update ADR 0003.
