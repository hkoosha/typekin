# PLAN: loose ends, known bugs, and future work

Merged on 2026-11-29 from PLAN_3.md (§1), PLAN_9.md (§2, §4) and PLAN_4.md (§3);
§5 holds what PLAN_1.md left when it was dropped the same day (all its phases
implemented; its decisions live in ADRs 0003 and 0036-0040). Those plans were
deleted in `03a3a03`; read them at `23254e2:PLAN_N.md`. This file was named
PLAN_2.md until `6eab850`; the operation-model PLAN_2.md that ADR 0033 records
is `23254e2:PLAN_2.md`, and today's `PLAN_2.md` holds a downstream consumer's
requests (its G2 deferred to `NOT_NOW.md`).

Revised on 2026-11-29 against the tree at `6eab850`.

- §1: loose ends found while reconstructing design history (see `adr/`).
- §2: known bugs.
- §3: error messages with your own wording: designed in `PLAN_2.md` G3.
- §4: the second domain (`refine`), moved out of PLAN_1.md as future work (the
  user's answer to Q44, 2026-11-28).
- §5: what PLAN_1.md left: deferred storage forms and its future work.

## 1. Loose ends

Each item says what is missing, not how to fix it.

Status (2026-11-29): removed as resolved or decided, with what covers them now:

- fast-suite proof coverage: `src/unit/t_proof.rs`
  (`proven_division_assumes_its_divisor_when_unsafe_is_allowed`,
  `opting_out_keeps_the_check`) and the `prove = [.., midpoint, isqrt]` lists in
  `src/e2e/fx_domain.rs`, which fail expansion when a forward is not proven;
- test recipes: `just test` runs everything, `just test-fast` the fast set;
  `test-all` and `test-slow` are gone;
- AArch64 opt-level z per-case crates (`outlines()`,
  `src/e2e/machinery/asm.rs`): AGENTS.md now requires them (machine outliner);
- `hide_in` on a private type: exercised by `Grade` (`fx_lit.rs`), `Packet`
  (`fx_marker_tree.rs`) and `Tagged` (`fx_compile_pass.rs`);
- "swap max with 0": niche storage, §5.1;
- `PLAN_WITHIN.md` and `arena/DEDUP.md`: archived in `arena/fin/`; the ADRs
  citing them are under "Stale references in ADRs" below.

Open:

- **Prelude shadowing in generated code.** Bitflag emits bare `Option`, `Some`,
  `None`, `Result`, `Ok`, `Err` and `Iterator` (`src/bitflag.rs`, e.g.
  `from_bits`, `try_as_known_bits_only`, `from_name`, `into_flag`, `iter*`), and
  integral's `try_make` emits a bare `Result` (both forms) and `Ok` (without
  validation; `make_fn_make_try`, `src/integral_items.rs`), so a caller type
  with one of those names breaks or changes the expansion. Text, packed,
  `friends` and `constructor` are unaudited. ADR 0016 records the rule (fully
  qualify prelude names) as not in force. The earlier fix and its
  `test_shadowed_prelude.rs` lived only in `git stash` and are gone.
- **Bitflag `Neg`.** A signed bitflag value type gets `Neg` by default, and
  `src/e2e/test_bitflag.rs` pins it (`signed_value_negates_*`). ADR 0009
  (Status, Consequences) still plans to reject `Neg` on bitflag values ("the
  meaningful complement is `Not`"). Decide, then implement or amend ADR 0009.
- **`konst` default vs Cargo feature unification.** The `nightly` feature flips
  the default `konst` for every crate in the build, which seems to contradict
  PHILOSOPHY.md ("enabling an unrelated feature must not silently require a new
  nightly gate"). Needs a decision (open in ADR 0015).
- **Dangling decision labels.** Code comments cite labels of deleted plans:
  `(D1)` and `(D8)` in `src/zz_lib.rs` (ADR 0035), `(D3)` in
  `src/integral_items.rs` (ADR 0004), `(D12)` in `src/zz_lib.rs`, `(D13)` in
  `src/zz_domain_float.rs` and `(D17)` in `src/zz_domain.rs` (ADR 0006), `(D16)`
  in `src/integral_cfg.rs` (ADR 0015). The same label means different decisions
  in different ADRs (D3: 0004, 0035; D8: 0015, 0035; D12: 0006, 0036), so each
  comment has to name its ADR.
- **Stale references in ADRs.**
  - Deleted plans: about 100 citations of `PLAN_1.md` (L1-L44, R1-R14, Q10-Q44),
    `PLAN_2.md` (W1-W12, D0.1-D0.8), `PLAN_3.md`, `PLAN_4.md` and `PLAN_9.md`
    (B1-B7). `PLAN_2.md` now leads to this file in history (ADRs 0012, 0033,
    0034 mean `23254e2:PLAN_2.md`), and unpinned `PLAN.md` (ADRs 0003-0006,
    0008-0010, 0015-0017, 0021, 0025) means older plans but resolves to this
    file. Decide whether to pin revisions or to restate the labels each ADR
    relies on (as ADR 0003 restates its evidence table).
  - `typekin_testing/` paths (ADRs 0004, 0013, 0019, 0020): the tests live in
    `src/e2e`.
  - The `test_slow` and `test_slow_wasm32` features (ADRs 0003, 0013, 0019,
    0020, 0026) are gone: slow modules are gated on `feature = "default"`.
  - `PLAN_WITHIN.md`, `PLAN_PACKED.md` and `DEDUP.md` (ADRs 0001, 0003, 0008,
    0012, 0013, 0016, 0023, 0024) moved to `arena/fin/`. Those archives keep
    their own stale paths (`DEDUP.md` §3 still describes the lossless-cast
    tables that range inclusion per pointer width replaced); they are history,
    not the contract.
- **`#[typekin::constructor]`** is still `#[doc(hidden)]` "experimental and
  unfinished" (`src/lib.rs`); finish or remove.
- **`with_const_map_fn`** survives beside `konst_map` only for compatibility
  (kept when `konst = nightly` started covering `map`; open in ADR 0015),
  against the no-compatibility rule in AGENTS.md.
- **`packed` opaque-source message.** When a packed record is a field in a
  window narrower than its `repr`, or a `Within` source, the "cannot prove"
  reason (`src/zz_domain_within.rs`) names the internal callback
  (`` `Inner`'s `valid = __typekin_packed_valid` is opaque to subdomain proofs ``).
- **Optimization: unchecked `NonZero` construction under `unsafe_code = deny`.**
  Under the default `unsafe_code = allow`, validated construction builds
  `NonZero` storage with `new_unchecked` after a debug-build zero test (ADR
  0039, U2). Under `deny` it still goes through `NonZeroX::new(raw)` and panics
  on zero (`StoragePlan::storage_expression`, `src/integral.rs`). LLVM drops
  that check only where it can derive `raw != 0` from the inlined validation:
  `Code64` in `src/e2e/asm_case_domain_int.rs` (pinned to `deny`;
  `domain = (-5..12 | 87..) & !{10} & !mul(3)` on `i64`) keeps a `test`/`je` and
  a panic block, so it is compared only as written (`DOMAIN_INT_WRITTEN`,
  `src/e2e/machinery/ops.rs`), not in `DOMAIN_INT_OPERATIONS`. Option: route
  zero into the existing rejection (`Err`, `_or_panic`) instead of a separate
  panic; measure with the `asm_case_*` probes.
- **Optimization: `AsRef<raw>` on `NonZero` storage.** Borrowing the primitive
  out of `NonZero` (or `Wrapping<NonZero>`) takes an `unsafe` pointer cast, so
  `Cfg::settle_as_ref` rejects `AsRef<raw>` for that storage;
  `Step::steps_between` borrows a copy instead (`&start.0.get()`).
  `impl From<&NonZero<T>> for &T` (`more_from_nonzero`, marked stable in nightly
  1.101) can restore `AsRef` without `unsafe` once `rust-version` (1.97) reaches
  the release that ships it; under the default `unsafe_code = allow` the cast
  would also be possible now. Enum and narrow storage hold no primitive to
  borrow, so neither helps them.

## 2. Known bugs

Status (2026-11-29): B1-B4 fixed by PLAN_1.md Phases 2 and 3, B5 by its ADR pass
(ADR 0003 now states both corrections), all removed from this section
(regression tests: `src/unit/t_integral.rs`
`operation_helper_flags_are_unknown`,
`rejects_range_where_overflow_is_reported`; `src/e2e/test_integral.rs`
`sequential_step_forward_panics_with_its_overflow_message` and
`sequential_shift_past_u32_amounts_overflows`; the `step` assembly case, whose
`main` runs without overflow checks). B6 and B7 are confirmed present on
2026-11-29.

For each entry:

1. check whether the bug is still present: read the code it names, then
   reproduce it once;
2. if it is gone, make sure a regression test covers it (add one if not), and
   delete the entry;
3. otherwise fix the root cause, with a regression test that fails on the old
   behavior (AGENTS.md).

### B6. Text's checked mutations panic inside generated code

- **Symptom.** `try_insert`, `try_insert_str`, `try_replace_range` and
  `try_truncate` carry `#[track_caller]`, but their `String` call sits in a
  closure (`self.map(|value| value.#call)`), so a panic there (an invalid index
  or char boundary) reports a location inside generated code. Under
  `enforcement = strict` the index is tested before the closure and panics at
  the caller's location; at the default `invariant` it does not.
- **Where.** `edit_forwards` in `src/text.rs`; the rule is `zz_lib::FnAttrs`.
  (Packed's `__typekin_packed_valid`, once listed here too, cannot panic: its
  checks are `try_make`, so it needs no `#[track_caller]`.)
- **Fix.** Call the `String` method in the attributed function itself, then
  validate; `#[track_caller]` on closures is unstable, so the closure has to go.
- **Test.** `src/e2e/test_panic_location.rs`: each of the four methods, given an
  invalid index, panics at the test's own file.

### B7. Text accepts `Rel` friends and generates nothing for them

- **Symptom.** Text accepts a self-only `Rel` friend (`zz_friend::TEXT`), but
  `make_comparison` (`src/text.rs`) emits `PartialEq`, `Eq`, `PartialOrd` and
  `Ord` unconditionally, so the declaration changes nothing; a conversion beside
  it (`friend = Self::into_inner(Self) -> Rel`, `RelatedText` in
  `src/e2e/fx_text.rs`) is accepted and ignored too. AGENTS.md requires a
  targeted diagnostic rather than silently accepted configuration.
- **Fix.** Either the comparisons depend on the declaration (as integral's do on
  `Rel`), or the declaration is rejected. Update AGENTS.md ("Text recognizes
  `Make`, self-only `Rel`, …") and ADR 0021 to match.
- **Test.** Per the fix: `assert_not_impl!` without the declaration, or a
  `src/unit` diagnostic.

### Also listed in §1

Some loose ends in §1 are bugs too: bare prelude names in bitflag's expansion
(prelude shadowing) and packed's opaque-source message naming an internal
callback. They stay there, with the rest of that list.

## 3. Future work: error messages with your own wording

The idea of PLAN_4.md (a per-type noun, the domain as data, no hand-written
Serde impls for a better message) is designed in `PLAN_2.md` G3, with the
message format every generated message follows (static part first, context
appended) and the amendment of ADR 0035 it needs; G4 extends it to text
callbacks that say why. Nothing here is implemented.

## 4. Future work: the accepted domain (`refine`)

Moved from PLAN_1.md (§3.8, L28, L30, Q38, and its reserved ADR 0041, never
written) on 2026-11-28 (Q44). Its reason in PLAN_1.md was to let a consumer
optimize before a signature changes at `total`. Under PLAN_1.md L44 and ADR 0028
no signature depends on a proof: at `panic_at = anything` every regular form
returns `T`, and below it nothing is proven. Narrowing `domain` itself already
gives the optimization. What a second domain would still add: validation and
storage follow a narrower domain while what dependents see stays the wider one.

### 4.1 Design (2026-11-08, adjusted 2026-11-28)

A type would have two domains: the API domain, written `domain`, and the
accepted domain, written `refine`.

| Domain          | Decides                                                                                                                                                                                                          |
|-----------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| API domain      | what other types see: the published `Within` form and 8-bit table (Q38), the "Cannot fail validation" doc lines, what `prove = [...]` is checked against                                                        |
| accepted domain | validation and optimization: every ingress (`try_make`, `of`, parsing, Serde, literal macros), result validation, which runtime checks proofs remove, enum storage's hull, `NonZero` inference, U1's assumptions |

- **Subset rule.** `refine` must be a subset of `domain`, equal or proper.
  Expansion checks it at every pointer width with the `Form` subset check
  (`zz_domain_within::subset`, as `primitive_verdict` in
  `src/integral_within.rs` uses it) and fails with a counterexample otherwise.
  Without `refine` the two are equal, which is today's single `domain`.
- **Callbacks.** `valid` callbacks belong to `domain`, where they block proofs
  as today. A value must pass them in both domains.
- **The catch, documented as the consumer's decision.** Values the API domain
  admits but the accepted domain rejects are no longer accepted: `try_make`
  returns `Err` for them, `of` panics, and deserializing them fails.
- **Storage is layout.** `NonZero` inference (and enum storage) follow the
  accepted domain, so narrowing it can change `size_of::<Option<W>>()`.

Worked example: `struct Pct(u8)` with `domain = ..=100`, at
`panic_at = anything`:

| `refine`        | `a \| b`                              | `a & b`                                            |
|-----------------|---------------------------------------|----------------------------------------------------|
| none (`..=100`) | `Pct`, validated: results reach `127` | `Pct`, `_proven`: at most `min(a, b)`              |
| `..=63`         | `Pct`, `_proven`: closed over `..=63` | `Pct`, `_proven`                                   |
| `1..=100`       | `Pct`, validated                      | `Pct`, validated: `1 & 2 = 0` is outside `1..=100` |

### 4.2 Open question

- **Q38. Which domain other types see.** Options:
  - the API domain (recommended). It is a sound over-approximation of every
    value the type holds, and narrowing the accepted domain never changes what
    dependents compile against;
  - the accepted domain. Dependents prove more, but a source's narrowing or
    widening changes their proofs.

### 4.3 Work, when taken up

1. Parse `refine` beside `domain` (`ValidationCfg::parse_attr`, `src/zz_lib.rs`)
   and resolve both (`ValidationCfg::resolve`).
2. Check at expansion that `refine` is a subset of `domain` at every pointer
   width; fail with a counterexample otherwise, or with a targeted diagnostic
   where the forms cannot decide it.
3. Route validation, proofs and storage choice through the accepted domain, and
   the published `Within` constants, doc lines and `prove` through the API
   domain (per Q38).
4. Tests: `src/unit` for the subset diagnostic, equal domains accepted, and
   `valid` beside `refine`; e2e for the catch (a value in `domain` but not in
   `refine` is rejected by `try_make`) and for a dependent's `Within` proof that
   keeps compiling after a narrowing.
5. Docs: the catch of narrowing, in `src/lib.rs` (README only if asked); an
   example with its expansion.
6. A new ADR for the two domains, and ADR 0006 (domain language) for `refine`
   and its subset check.
7. Later: const-callable `valid` callbacks in `refine`, if rustc can evaluate
   them to prove the subset.

## 5. Left from PLAN_1.md

PLAN_1.md (check levels, operation forms, removing checks) was implemented in
full and dropped on 2026-11-29. These items were outside its phases or were
deferred by its answers.

### 5.1 Deferred forms

- **U6, pattern-type storage** (Q27: "U6 later"; ADR 0039). Storage whose type
  carries the domain as a pattern type, so that rustc and LLVM know it at any
  hull size where enum storage stops at 4 096 values. Only behind the crate's
  `nightly` Cargo feature: pattern types are an incomplete internal rustc
  feature. Needs `unsafe_code = allow`, a `debug_assert!` of its fact as U1-U5
  have, and an assembly case against U1's `assert_unchecked`.
- **Niche storage (ADR 0034, settling Q22).** Accepted, not implemented: an
  opt-in storage (working name `with = niche_storage`) for a domain that
  includes 0 and excludes some value at every pointer width; it maps one
  excluded value onto 0 (for example, swaps an excluded `MAX` with 0) and stores
  the result in `NonZero*`, so that `Option<W>` gets a niche. ADR 0011 and ADR
  0038 reserve its place in the storage precedence (enum, `NonZero`, niche,
  `Wrapping`); `StoragePlan` would gain it as another `Base` arm. Bitflag value
  types would take it only through `with = niche_storage` in their nested
  `integral = [..]`, as they take enum storage.

### 5.2 Future work named by PLAN_1.md §13

- **Friends' domains below `panic_at = anything`.** How `of` could learn and
  check the domain of a friend that is neither a typekin type nor a primitive,
  so that such a friend keeps `of` below `panic_at = anything` too (today `of`
  over such friends becomes `try_of`; `Within` friends keep `of`).
- **`refine`**: §4. (PLAN_1.md §13 also named Serde messages; ADR 0035 has since
  moved Serde to the literal messages, and `PLAN_2.md` G3 appends the value.)
