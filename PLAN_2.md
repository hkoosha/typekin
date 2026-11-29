# PLAN_x: loose ends, known bugs, and future work

Merged from PLAN_x.md (§1), PLAN_9.md (§2, §4), and PLAN_x.md (§3) on
2026-11-29; §5 holds what PLAN_x.md left when it was dropped the same day (all
its phases implemented; its decisions live in ADRs 0003 and 0036-0040, the plan
itself in git history).

- §1: loose ends found while reconstructing design history (see `adr/`).
- §2: bugs found while reworking PLAN_x.md against the 2026-11-28 tree.
- §3: error messages with your own wording, an idea only.
- §4: the second domain (`refine`), moved out of PLAN_x.md as future work (the
  user's answer to Q44, 2026-11-28).
- §5: what PLAN_x.md left: deferred storage and unsafe forms, its future work,
  and its labels that the ADRs cite.

## 1. Loose ends

Each item says what is missing, not how to fix it.

- **Prelude shadowing in generated code.** Bitflag emits bare `Option`,
  `Result`, and `Iterator` (`src/bitflag.rs`, e.g. `from_bits`,
  `try_as_known_bits_only`, `iter*`), so a caller type with one of those names
  breaks or changes the expansion. Other families are unaudited. A fix and a
  `test_shadowed_prelude.rs` test exist only in `git stash list`
  (`stash@{0..2}`, based on an old tree); never landed.
- **Fast-suite proof coverage.** Three `t_proof` tests were deleted when tests
  moved to `typekin_testing` (proven division, proven core-int method, unproven
  add keeps validation). Only the `test_slow` assembly tests cover them now.
- **Bitflag `Neg`.** Since P1.1 a signed bitflag value type gets `Neg` by
  default; `PLAN.md` §7 says to reject `Neg` on bitflag values and ship both
  together. Not done.
- **`konst` default vs Cargo feature unification.** The `nightly` feature flips
  the default `konst` for every crate in the build, which seems to contradict
  PHILOSOPHY.md ("enabling an unrelated feature must not silently require a new
  nightly gate"). Needs a decision (ADR 0015).
- **Dangling decision labels.** Code comments cite `(D3)`, `(D12)`, `(D13)`,
  `(D16)`, `(D17)` from plans that were never committed; point them at ADR 0004
  (D3), ADR 0006 (D12, D13, D17) and ADR 0015 (D16).
- **`#[typekin::constructor]`** is still `#[doc(hidden)]` "experimental and
  unfinished"; finish or remove.
- **`PLAN_WITHIN.md`** paths and checkboxes are stale (README section and
  `my_within` exist).
- **Stale notes.** `arena/DEDUP.md` §3 still says the lossless-cast tables were
  kept (code now uses range inclusion per pointer width) and its file paths are
  outdated.
- **Test recipes.** `just test-all` is an alias of `test-slow`, so it runs
  neither the cross-target nor the wasm32 features.
- **AArch64 opt-level z per-case crates** (`outlines()` in
  `typekin_testing/src/machinery/asm.rs`): kept when z was opt-in; z is now part
  of `test_slow`. Confirm it is still wanted.
- **`test_hide`** may no longer exercise a private type hidden by `hide_in`
  after the fixture move (flagged, unverified).
- **`with_const_map_fn`** survives beside `konst_map` only for compatibility
  (kept when `konst = nightly` started covering `map`), against the
  no-compatibility rule in AGENTS.md.
- **`packed` opaque-source message.** When a packed record is a field in a
  window narrower than its `repr`, or a `Within` source, the "cannot prove"
  reason names the internal callback
  (`` `Inner`'s `valid = __typekin_packed_valid` is opaque to subdomain proofs ``).
- **Optimization: unchecked `NonZero` construction under `unsafe_code = deny`.**
  Under the default `unsafe_code = allow`, validated construction builds
  `NonZero` storage with `new_unchecked` after a debug-build zero test (ADR
  0039, U2). Under `deny` it still goes through `NonZeroX::new(raw)` and panics
  on zero (`StoragePlan::storage_expression`, `src/integral.rs`). LLVM drops
  that check only where it can derive `raw != 0` from the inlined validation:
  `Code64` in `src/e2e/asm_case_domain_int.rs` (pinned to `deny`;
  `domain = (-5..12 | 87..) & !{10} & !mul(3)` on `i64`) keeps a `test`/`je` and
  a panic block, so its exact comparison against a hand-written probe is not in
  `DOMAIN_INT_OPERATIONS`. Option: route zero into the existing rejection
  (`Err`, `_or_panic`) instead of a separate panic; measure with the
  `asm_case_*` probes.
- **Optimization: `AsRef<raw>` on `NonZero` storage.** Borrowing the primitive
  out of `NonZero` (or `Wrapping<NonZero>`) takes an `unsafe` pointer cast, so
  `Cfg::settle_as_ref` turns `AsRef<raw>` off for that storage and rejects an
  explicit `with = as_ref_`; `Step::steps_between` borrows a copy instead
  (`&start.0.get()`). `impl From<&NonZero<T>> for &T` (`more_from_nonzero`,
  marked stable in nightly 1.101) can restore `AsRef` without `unsafe` once
  `rust-version` reaches the release that ships it; under the default
  `unsafe_code = allow` the cast would also be possible now. Enum and narrow
  storage reject `AsRef<raw>` for the same reason.
- swap max with 0, zero it fits on Option

## 2. Known bugs

Status (2026-11-29): B1-B4 fixed by PLAN_x.md Phases 2 and 3, B5 by its ADR pass
(ADR 0003 now states both corrections), all removed from this section
(regression tests: `src/unit/t_integral.rs`
`operation_helper_flags_are_unknown`,
`rejects_range_where_overflow_is_reported`; `src/e2e/test_integral.rs`
`sequential_step_forward_panics_with_its_overflow_message` and
`sequential_shift_past_u32_amounts_overflows`; the `step` assembly case, whose
`main` runs without overflow checks). The rest is not implemented.

Fix each bug below if it is still present when this plan is worked. For each
entry:

1. check whether the bug is still present: read the code it names, then
   reproduce it once;
2. if it is gone, make sure a regression test covers it (add one if not), and
   delete the entry;
3. otherwise fix the root cause, with a regression test that fails on the old
   behavior (AGENTS.md).

Code references are to the 2026-11-28 tree.

### B6. Gaps in the `#[track_caller]` rule

- **Symptom.** ADR 0033 records that text's `try_insert`, `try_insert_str`,
  `try_replace_range` and `try_truncate` carry `#[track_caller]`, but their
  `String` call sits in a closure, so a panic there (an invalid index or char
  boundary) still reports a location inside generated code. Packed's
  `__typekin_packed_valid` is not marked at all.
- **Where.** The text forwards in `src/text.rs` (`edit_forwards`); the packed
  validation callback in `src/packed.rs`; the rule is `zz_lib::FnAttrs`.
- **Still present (2026-11-29).** Under text `enforcement = strict` the index is
  tested before the closure and panics at the caller's location; at the default
  `invariant` the `String` call still panics inside the closure.
- **Fix.** Make the `String` call reach the caller's location (no closure
  between the attributed function and the panicking call), and apply `FnAttrs`
  to packed's callback.
- **Test.** e2e: a panic hook captures `PanicHookInfo::location()` and shows the
  test's own file for each of the four text methods.

### B7. Text accepts `_(Self) -> Rel` and generates nothing for it (unverified)

- **Symptom.** [INFERENCE] Text accepts a self-only `Rel` friend
  (`src/zz_friend.rs`, `TEXT`), but its comparisons come from `make_comparison`
  (`src/text.rs`) unconditionally, so the declaration changes nothing. AGENTS.md
  requires a targeted diagnostic rather than silently accepted configuration.
  The e2e test (`src/e2e/test_text.rs`) only checks that validation is
  preserved.
- **Still present (2026-11-29).** PLAN_x.md Phase 10 added text `enforcement`
  and `typekin` `Make` friends, but left `Rel` as it was.
- **Fix, once confirmed.** Either the comparisons depend on the declaration (as
  integral's do on `Rel`), or the declaration is rejected.
- **Test.** Per the fix: `assert_not_impl!` without the declaration, or a
  `src/unit` diagnostic.

### Also listed in §1

Some loose ends in §1 are bugs too: bare prelude names in bitflag's expansion
(prelude shadowing) and packed's opaque-source message naming an internal
callback. They stay there, with the rest of that list.

## 3. Future work: error messages with your own wording

Status (2026-11-28): idea only, nothing designed or implemented.

### 3.1 Goal

- Error messages with your own wording: typekin's errors name the type and range
  (Percent: value 500 not in 0..=100), but you can't supply your own noun or
  message. Adding that would delete the pixels! macro in face.rs (it restates
  each range and adds const assertions to keep them in sync) and FaceText's
  hand-written serde impls.

### 3.2 Open points

- ADR 0035 makes every panic message a literal `{Type}: {subject} {verdict}`
  that is never formatted and never carries the value, so today's message reads
  `Percent: value not in 0..=100`, without `500`. The design has to say whether
  your own wording stays a literal without the value, or whether it reopens ADR
  0035.
- `face.rs` and `FaceText` are not in this repository. Name the consumer crate
  they come from, so that the design can check that it covers both uses: the
  ranges `pixels!` restates, and the serde impls.
- Serde still reports `"invalid value"` (ADR 0035 leaves its move to `Messages`
  to a later plan). Your own wording reaching Serde's errors would cover that
  too.

## 4. Future work: the accepted domain (`refine`)

Moved from PLAN_x.md (§3.8, L28, L30, Q38, ADR 0041) on 2026-11-28 (Q44). Its
reason in PLAN_x.md was to let a consumer optimize before a signature changes at
`total`. Under PLAN_x.md L44 and ADR 0028 no signature depends on a proof: at
`panic_at = anything` every regular form returns `T`, and below it nothing is
proven. Narrowing `domain` itself already gives the optimization. What a second
domain would still add: validation and storage follow a narrower domain while
what dependents see stays the wider one.

### 4.1 Design (2026-11-08, adjusted 2026-11-28)

A type would have two domains: the API domain, written `domain`, and the
accepted domain, written `refine`.

| Domain          | Decides                                                                                                                                                                                                          |
|-----------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| API domain      | what other types see: the published `Within` form and 8-bit table (Q38), the "Cannot fail validation" doc lines, what `prove = [...]` is checked against                                                        |
| accepted domain | validation and optimization: every ingress (`try_make`, `of`, parsing, Serde, literal macros), result validation, which runtime checks proofs remove, enum storage's hull, `NonZero` inference, U1's assumptions |

- **Subset rule.** `refine` must be a subset of `domain`, equal or proper.
  Expansion checks it at every pointer width with the `Form` subset check
  (`subset`, as `primitive_verdict` uses it, `src/integral_within.rs:320-360`)
  and fails with a counterexample otherwise. Without `refine` the two are equal,
  which is today's single `domain`.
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

1. Parse `refine` beside `domain` (`ValidationCfg::parse_attr`,
   `src/zz_lib.rs:1211-1223`) and resolve both (`ValidationCfg::resolve`,
   `:1044-1062`).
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

## 5. Left from PLAN_x.md

PLAN_x.md (check levels, operation forms, removing checks) was implemented in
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
  excluded value onto 0 and stores the result in `NonZero*`, so that `Option<W>`
  gets a niche. ADR 0011 and ADR 0038 reserve its place in the storage
  precedence (enum, `NonZero`, niche, `Wrapping`); `StoragePlan` would gain it
  as another `Base` arm. The §1 note "swap max with 0" is the same idea.

### 5.2 Future work named by PLAN_x.md §13

- **Friends' domains below `panic_at = anything`.** How `of` could learn and
  check the domain of a friend that is neither a typekin type nor a primitive,
  so that such a friend keeps `of` below `panic_at = anything` too (today `of`
  over such friends becomes `try_of`; `Within` friends keep `of`).
- **Serde messages** and **`refine`**: §3.2 and §4.

### 5.3 References to PLAN_x.md

ADRs 0003-0040, PLAN_x.md and this file cite PLAN_x.md sections and its decision
labels (L1-L44, R1-R14, Q10-Q44). With the file deleted they resolve only
through git history. Decide whether that is enough, or whether each ADR should
restate the labels it relies on (as ADR 0003 restates its evidence table) and
drop the PLAN_x.md references.
