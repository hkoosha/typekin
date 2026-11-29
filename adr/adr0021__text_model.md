# ADR 0021: Text model

- Status: Accepted (implemented)
- Date: 2026-11-04
- Related: `src/text.rs`, `src/lib.rs` (`text` docs), README, PHILOSOPHY.md,
  AGENTS.md; ADR 0002, 0006, 0007, 0008, 0015

## Context

`#[text]` wraps a `String` with a validation invariant. Any mutable alias to the
inner `String` would let callers break that invariant, and mutation that can
fail has to decide what happens to the value.

## Decision

- No mutable escape hatches: no `DerefMut`, `AsMut<str>`, `as_mut_str`,
  `&mut String`, `drain` or other guard APIs. Only read-only access (`&str`,
  `Deref<str>`, `AsRef`, `Borrow`).
- Validators take `&str`, so validation needs no ownership transfer or clone.
- The base mutation is `map(self, FnOnce(&mut String)) -> Result<Self, ()>`: it
  consumes self, mutates, revalidates. On failure the candidate is dropped;
  there is no clone and no rollback. If the closure panics, the consumed value
  is dropped.
- Failure is `Err(())` (`src/text.rs:457-560`).
- Validation is `valid = …` **or** `domain = {"a", "b"}`, never both
  (`"valid" and "domain" cannot be used together`, `src/text.rs:251`).
- Literal `domain` uses the set braces of ADR 0006 but keeps its own parser; it
  does not go through the integral range parser. Duplicates are rejected;
  `domain = {}` admits nothing.
- Infallible `From<String>`/`From<&str>` only without validators.
- `Display` is on by default (`without = [display]` opts out).
- No literal macro for text.
- `std = true` (default) emits `::std` paths; `std = false` emits `::alloc`
  (`src/text.rs:195-202`).
- Rustdoc on `typekin::text` warns that text is not an enum replacement
  (`src/lib.rs:473`): heap `String`, not `Copy`, string comparisons, typos in
  match arms still compile.
- Allocation claim (README:27) is limited: text allocates only when the
  underlying `String` operation does.
- **`#[derive(Default)]` is consumed** (2026-11-28). Written below
  `#[typekin::text(..)]`, typekin takes `Default` (bare or by its `core`/`std`
  path) out of the derive list and generates `Default` and
  `pub const EMPTY: Self` as `Self(String::new())`: no runtime check, no
  allocation, const on stable. Left to rustc, the derive would build `""` inside
  the private module without validation. It is decided at expansion: accepted
  without validation or with a `domain` holding `""`, an error at `Default` for
  a domain without it, and an error for `valid` callbacks, whose answer for `""`
  typekin cannot know. User: "make it an error for types with a callback to have
  default"; the hand-written `Default` through `try_make` stays the way there. A
  derive above the attribute runs before typekin and is not seen.
- **`with = default_or_panic` for callback types** (2026-11-28). Opt-in
  replacement for the derive: `Default` runs the callbacks on `""` and builds
  `String::new()`, or panics when they reject it; no `EMPTY`, which cannot run
  the callbacks. The name states the panic, as `_or_panic` does elsewhere. It is
  an error beside `#[derive(Default)]` and without callbacks, where typekin
  decides `""` at expansion (always valid, or always a panic). The derive with a
  callback stays an error and names the flag. Integral and float got the same
  pair, building the primitive's zero.
- **`const impl Default` by `konst_default`** (2026-11-28). User: "treat like
  other const stuff". `Default` is const only on nightly (`const_default`), so
  `konst_default` is a nightly-only flag: on under `konst = nightly` (text: also
  by the `text` master), off under the stable default. The check is inline
  rather than through `try_make`, so `konst_default` alone makes it const.

## Rejected alternatives

- **`DerefMut` / `AsMut<str>` / `&mut String` / `drain`.** They would expose an
  invalid state; such APIs "cannot and MUST NOT be generated".
- **Validators taking `String`.** Would "require cloning or consume the value
  being constructed".
- **`Err(String)` (return the invalid candidate).** For construction it would
  mirror integral's `Err(raw)`. For mutation the original valid value cannot be
  kept without clone or rollback, so the meaning is ambiguous. User: "It's
  confusing what's being returned. So no." A separately named recovery API with
  a concrete `RejectedText`-style wrapper is deferred, not built.
- **Restoring the original on failure.** Needs "cloning, allocation, or an
  operation-specific rollback log".
- **`valid` AND `domain` composed.** The first text plan composed them with
  logical AND; `184d932` made them exclusive ("Choose exactly one validation
  mode"). No reason recorded for the reversal.
- **Text `domain` through the integral range/expression grammar.** Text
  membership got its own parser so it does not disturb integral's; later kept as
  a literal list (now `{…}`) rather than adopting the expression grammar.
- **`Display` opt-in (`with = [display]`).** Was the earlier rule; flipped in
  `048618f` ("Make display behave as core"). No further reason recorded.
- **`AddAssign` for text.** Deferred: a transactional version "must leave the
  live wrapper valid after validation failure or panic", which needs a clone.
- **Literal macro for text.** "Owned `String` construction is not const on
  stable." (`EMPTY` is the exception: the empty `String` is const.)
- **A validating, panicking `Default` for callback types by default.** Offered
  as the generated fallback; the user first chose an error, then the opt-in
  `default_or_panic` above, so the panic is never implicit.
- **"Text doesn't allocate itself" in README.** Too broad:
  `try_from_str`/`From<&str>` call `String::from`, `map` and push may
  reallocate.

## Consequences

- Every mutation pays a full revalidation; a failed mutation loses the value.
- Callers cannot recover a rejected candidate until a named recovery API exists.
- Operators like `Add<&str>` panic via `map` (see ADR 0022 for the
  panic-vs-`Result` rule).

## Amendment 2026-11-28: `master@23254e2:PLAN_1.md` (Phases 4b, 10)

- Blind trust is gone from text (`with_blind_trust`, `_blind_trust`, the
  `unsafe` friend) (ADR 0040); text `typekin` friends (below) take its place
  where the source's domain is known.
- Text accepts `enforcement` (ADR 0036); its meanings are in the 2026-11-29
  amendment. Text still has no `unsafe_code` key.

## Amendment 2026-11-29: `enforcement` and `typekin` friends

- **`lax`**: panicking ingress (text `+`, friend `of` construction,
  `with = default_or_panic`) validates only with debug assertions, so a release
  build can hold a value outside the domain. A `lax` text publishes no domain.
  Fallible paths (`try_*`, `FromStr`, Serde) validate in every build.
- **`invariant`** (default): as before; every path validates.
- **`strict`**: `try_insert`, `try_insert_str`, `try_replace_range`,
  `try_truncate` and `try_remove` test their index first and panic with
  `{Type}: index outside the text or inside a character`, a new
  `Failure::TextIndex` row, instead of `String`'s own message. This deviates
  from ADR 0035, which reuse existing rows for `strict` prechecks: no existing
  row describes an index.
- **`typekin` friends**: `friend = typekin _(Source) -> Make`, where `Source` is
  a typekin text type, converts through `Source::into_inner`. Every text type
  publishes hidden `__TYPEKIN_TEXT_V1_VALUES` (its literal domain; `None`
  without one, with `valid` callbacks, or under `lax`) and
  `__TYPEKIN_TEXT_V1_LAX`. The target's hidden `__TYPEKIN_TEXT_IMPLIED_{n}`,
  evaluated by `cargo check`, is true when every source literal lies in the
  target's literal domain; construction then skips validation, otherwise it
  validates and panics as before. A target with `valid` callbacks is never
  implied. Errors: a `lax` source (fails to compile), `Self`, an explicit
  conversion, a friend without `Make`.

## Amendment 2026-11-29: `Rel` rejected, checked edits without a closure

- **`Rel` friends are rejected.** Text always compares with itself, so the
  self-only `Rel` friend it accepted generated nothing. It is now an error
  ("text always compares with itself; remove the `Rel` friend"), also beside
  `Make` (ADR 0008). A friend without capabilities (`friend = convert(Source)`,
  text's default is none) generated nothing either and is an error too. Text
  friends are `Make` only.
- **Checked edits call `String` directly.** `try_insert`, `try_insert_str`,
  `try_replace_range`, `try_truncate` (and `try_push`, `try_push_str`,
  `try_clear`, `try_retain`) move the `String` out, call its method in the
  generated function itself, then validate with `try_make`. They no longer go
  through `map`'s closure, where `#[track_caller]` did not reach, so an invalid
  index panics at the caller's location at every `enforcement`
  (`src/e2e/test_panic_location.rs`).

## Sources

- omp sessions 01a14b74 (2026-10-17), 01a14d75 (2026-10-18), 01a0f766
  (2026-10-01)
- omp session 01a14b3f (2026-10-17)
- omp sessions 01a11d13 (2026-10-08), 01a0fb72 (2026-10-02)
- omp session 01a1a5e0 (2026-11-04) (enum warning)
- commit `184d932`; old text plan `master@a2c7f6c:PLAN.md`
- `master@a2c7f6c:PLAN.md`, `8d41b61:PHILOSOPHY.md`, `a03de93:PLAN_TODO.md`,
  `556c009:PLAN_COMPILE_TIME.md`; PHILOSOPHY.md (rejected-text rationale)
