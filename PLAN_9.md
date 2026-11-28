# PLAN_9: known bugs, and `refine` as future work

Status (2026-11-28): nothing implemented. §1 collects the bugs found while
reworking PLAN_1.md against the 2026-11-28 tree. §2 holds the second domain
(`refine`), moved out of PLAN_1.md as future work (the user's answer to Q44,
2026-11-28).

## 1. Bugs

Fix each bug below if it is still present when this plan is worked. Earlier
plans (PLAN_1.md, PLAN_2.md, PLAN_3.md) may fix some of them first; each entry
names the step that would. For each entry:

1. check whether the bug is still present: read the code it names, then
   reproduce it once;
2. if it is gone, make sure a regression test covers it (add one if not), and
   delete the entry;
3. otherwise fix the root cause, with a regression test that fails on the old
   behavior (AGENTS.md).

Code references are to the 2026-11-28 tree.

### B1. `sequential` accepts shift amounts above `u32::MAX` truncated

- **Symptom.** At the default `panic_at = anything`, a `sequential` or `counter`
  wrapper with shifts re-enabled (`with = math_shl`, `math_shr`) treats an
  amount of 2^32 + k as k on 64-bit targets: no panic, a wrong result.
- **Where.** The shift amount is a `usize`, and `method_rhs`
  (`src/integral_compute.rs:251-257`) casts it with `rhs as u32`. `panicking`'s
  `Arithmetic::Checked` arm (`:286-300`) emits `checked_shl(rhs as u32)`. Below
  `anything`, `checked()` (`:362-377`) already returns `None` for an amount
  above `u32::MAX`, so only the default level is wrong. The wrapping forms are
  unaffected, because BITS divides 2^32.
- **May be fixed by.** Nothing planned (it was PLAN_1.md R6 and Phase 0 step 3
  before this plan took it over).
- **Fix.** Route the `Checked` arm through the same amount guard as
  `checked()`, so one emitter owns the shift amount.
- **Test.** e2e, in a `mod pointer_width_64`: a `sequential` wrapper with
  shifts re-enabled panics with its `arithmetic overflow` message on an amount
  of 2^32 + 1.

### B2. `without = fn_math_*` with its operator on calls a missing helper

- **Symptom.** `without = fn_math_neg` (or `fn_math_add` and the rest) while
  the operator itself stays on expands to a call of a helper that is not
  generated. rustc, not typekin, reports it (E0599 "no method named `_neg`
  found").
- **Where.** `make_fn_math_helpers` skips the helper when its flag is off
  (`src/integral_items.rs:195-215`); the operator impls call it
  unconditionally (`src/integral_impls.rs:795-798`, `:876-877`). No
  `deny_flags` rule ties `math_X` to `fn_math_X`.
- **May be fixed by.** PLAN_1.md Phase 2, step 2: the helpers and the
  `fn_math_*` flags go (L16).
- **Fix, if still present.** Remove the helpers and flags as PLAN_1.md L16
  decides. Only if that is not planned any more: a targeted diagnostic for
  `without = fn_math_X` beside `math_X`, reported at the flag.
- **Test.** `src/unit`: the removed flags are unknown (or the diagnostic).

### B3. `Step` panics at `panic_at = nothing`

- **Symptom.** `with = range` beside `panic_at = nothing` still emits `Step`,
  whose `forward` and `backward` panic on overflow, against ADR 0028's promise
  that nothing panics at `nothing`.
- **Where.** `make_range`/`step_direction` (`src/integral_impls.rs:133-221`)
  override `steps_between`, `forward_checked`, `backward_checked`,
  `forward_overflowing` and `backward_overflowing`, but not `forward` or
  `backward`. Core's default is
  ``forward_checked(..).expect("overflow in `Step::forward`")`` (nightly
  `core/src/iter/range.rs:117`). `settle_panic_at`
  (`src/integral_cfg.rs:1177-1229`) does not reject `range`.
- **May be fixed by.** PLAN_1.md Phase 2, step 3 (R13, confirmed 2026-11-28).
- **Fix.** `with = range` beside `panic_at = nothing` is an error, reported at
  `range`: an overflowing step is a reported failure there, and `Step` cannot
  return it.
- **Test.** `src/unit`: the diagnostic.

### B4. `Step::forward` ignores the profile's overflow rule

- **Symptom.** At `panic_at = anything`, `Step::forward`/`backward` of every
  `range` wrapper use core's default, which panics in every build with core's
  message. An `int` wrapper should behave like its primitive (L27): panic under
  `overflow-checks`, wrap otherwise. A `sequential` one should panic with its
  own `arithmetic overflow` message.
- **Where.** As B3.
- **May be fixed by.** PLAN_1.md Phase 2, step 3 (R13's `anything` half).
- **Fix.** Override `forward` and `backward` through `Maker::compute`, like the
  checked and overflowing methods.
- **Test.** e2e: `sequential` panics with its own message; a fixture crate
  built in release without overflow checks shows `int` wrapping.

### B5. ADR 0003 has two stale statements

- **Symptom.** ADR 0003 says a wrong proof with `NonZero` storage "reaches
  `new_unchecked`, i.e. UB" (line 77). Generated code builds `NonZero` storage
  with `NonZeroX::new` and panics on zero (`storage_expression`,
  `src/integral.rs:845-872`), so a wrong proof panics there. It also calls
  `prove = [...]` "a checked contract" (line 47), against PLAN_1.md L26.
- **May be fixed by.** PLAN_1.md Phase 0, step 2.
- **Fix.** Correct both statements.

### B6. Gaps in the `#[track_caller]` rule

- **Symptom.** ADR 0033 records that text's `try_insert`, `try_insert_str`,
  `try_replace_range` and `try_truncate` carry `#[track_caller]`, but their
  `String` call sits in a closure, so a panic there (an invalid index or char
  boundary) still reports a location inside generated code. Packed's
  `__typekin_packed_valid` is not marked at all.
- **Where.** The text forwards in `src/text.rs`; the packed validation callback
  in `src/packed.rs`; the rule is `zz_lib::FnAttrs`.
- **May be fixed by.** Nothing planned.
- **Fix.** Make the `String` call reach the caller's location (no closure
  between the attributed function and the panicking call), and apply
  `FnAttrs` to packed's callback.
- **Test.** e2e: a panic hook captures `PanicHookInfo::location()` and shows
  the test's own file for each of the four text methods.

### B7. Text accepts `_(Self) -> Rel` and generates nothing for it (unverified)

- **Symptom.** [INFERENCE] Text accepts a self-only `Rel` friend
  (`src/zz_friend.rs:211-223`), but its comparisons come from
  `make_comparison` (`src/text.rs:902-940`) unconditionally, so the declaration
  changes nothing. AGENTS.md requires a targeted diagnostic rather than
  silently accepted configuration. The e2e test (`src/e2e/test_text.rs:723-737`)
  only checks that validation is preserved.
- **May be fixed by.** PLAN_1.md Phase 10 (text) may settle text friends.
- **Fix, once confirmed.** Either the comparisons depend on the declaration (as
  integral's do on `Rel`), or the declaration is rejected.
- **Test.** Per the fix: `assert_not_impl!` without the declaration, or a
  `src/unit` diagnostic.

### Also tracked elsewhere

PLAN_3.md lists further loose ends, some of them bugs: bare prelude names in
bitflag's expansion (prelude shadowing) and packed's opaque-source message
naming an internal callback. They stay there, with the rest of its list.

## 2. Future work: the accepted domain (`refine`)

Moved from PLAN_1.md (§3.8, L28, L30, Q38, ADR 0041) on 2026-11-28 (Q44). Its
reason in PLAN_1.md was to let a consumer optimize before a signature changes at
`total`. Under PLAN_1.md L44 and ADR 0028 no signature depends on a proof: at
`panic_at = anything` every regular form returns `T`, and below it nothing is
proven. Narrowing `domain` itself already gives the optimization. What a second
domain would still add: validation and storage follow a narrower domain while
what dependents see stays the wider one.

### 2.1 Design (2026-11-08, adjusted 2026-11-28)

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

### 2.2 Open question

- **Q38. Which domain other types see.** Options:
  - the API domain (recommended). It is a sound over-approximation of every
    value the type holds, and narrowing the accepted domain never changes what
    dependents compile against;
  - the accepted domain. Dependents prove more, but a source's narrowing or
    widening changes their proofs.

### 2.3 Work, when taken up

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
   `refine` is rejected by `try_make`) and for a dependent's `Within` proof
   that keeps compiling after a narrowing.
5. Docs: the catch of narrowing, in `src/lib.rs` (README only if asked); an
   example with its expansion.
6. A new ADR for the two domains, and ADR 0006 (domain language) for `refine`
   and its subset check.
7. Later: const-callable `valid` callbacks in `refine`, if rustc can evaluate
   them to prove the subset.
