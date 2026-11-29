# PLAN_0: open loose ends, consolidated

## 1. Open

Each item says what is missing, not how to fix it.

### 1.1 Missing diagnostics

- **Friend flags that break the protocol.** `without = friend_seal`,
  `without = friendzone_seal` and `without = friendzone_friend_make` are
  accepted, and the expansion then fails in rustc ("cannot find trait `Seal` in
  this scope", "cannot find trait `Make`", "the trait bound `A: Seal` is not
  satisfied") with no typekin diagnostic. Reproduced on 2026-11-29 in a scratch
  crate. `without = self_friend_make` compiles. (`arena/todo1`; its other half,
  `without = fn_math_X`, is now "unknown flag".)
- **Text friends without capabilities.** `friend = convert(Source)` (no
  `-> ...`) is accepted on text and generates nothing
  (`CapabilityFreeFriendText`, `src/e2e/fx_text.rs`); text's capability default
  is empty. AGENTS.md asks for a diagnostic instead of silently accepted
  configuration. (`PLAN.md`)

### 1.2 Diagnostic placement

- **"unknown attribute" points at the value.** `zz_lib::parse_inner` reports it
  at `stream.span()`, after the `=`, while `here` holds the key's span (code
  reading, `src/zz_lib.rs`). (`arena/todo0`)

### 1.3 Generated code

- **`#[track_caller]` on functions that no longer panic.** Under
  `unsafe_code = deny`, a validated `NonZero` wrapper's `try_make` and `_or_err`
  keep `#[track_caller]`, though zero now goes into their `Err`.
  `zz_lib::FnAttrs` asks for it only where the body can panic. (`PLAN.md`)
- **Enum storage's zero-free construction.** Enum storage's `__typekin_store`
  still returns an `Option` that validated construction unwraps separately; it
  could join the validation's rejection as `NonZero` now does. Measure with the
  `asm_case_*` probes; the default output changes broadly. (`PLAN.md`)
- **Prelude coverage gaps.** Attribute names (`derive`, `inline`, `repr`, `doc`)
  stay bare; built-ins cannot be shadowed silently, but `derive` could be. Text
  with `std = false` is not in the shadowing fixture
  (`src/e2e/fx_shadowed_prelude.rs`), because the fast `e2e` crate has no
  `extern crate alloc`. (`PLAN.md`)

### 1.4 Documentation

- **Arena citations in ADRs.** ADRs 0010 and 0012 cite plans that live only in
  the arena repository's own history, which no `master@<sha>:` form reaches.
  (`PLAN.md`)

### 1.5 Open question

- **Should `circular` drop its linear conversions, as it drops ordering?** Its
  preset turns off the restricted math and `ORDERING`
  (`src/zz_profile_integral.rs`, `PROFILES`); `into_*`, `Into` and the
  `try_into_*` stay. (`arena/todo1`)

