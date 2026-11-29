# ADR 0036: `enforcement`: who checks what, and when

- Status: Accepted (implemented)
- Date: 2026-11-28
- Related: `src/integral_cfg.rs` (`WrapperWide`, `settle_panic_at`,
  `translate`), `src/integral_compute.rs` (`Maker::compute`, `panicking`,
  `reported`, `checked`), `src/zz_lib.rs` (`Validation`, `Check`, `Failure`),
  `src/integral_proof.rs` (`closure_policy`), `src/zz_forward.rs` (`CORE_INT`,
  `Panics`); ADR 0003, ADR 0004, ADR 0012, ADR 0023, ADR 0024, ADR 0028, ADR
  0033, ADR 0035, ADR 0037

## Context

Generated integral code runs two kinds of checks. rustc's own (overflow, `/ 0`,
shift amounts) follow the build: some panic only under `overflow-checks`, some
in every build. Typekin's own (validation, `sequential`'s overflow) run in every
build. `panic_at` (ADR 0028) decides which failures surface as `Result`, but
nothing lets a user drop typekin's checks from release builds, or make typekin
check what rustc may leave unchecked.

A probe (stable 1.99.1, `-O`, both `overflow-checks` settings) gives two
classes:

- **class B** panics only with `overflow-checks`: overflow, shift ≥ BITS,
  `-MIN`, `MIN.abs()`, `pow`, `next_power_of_two`, `next_multiple_of`;
- **class A** panics in every build: `/ 0`, `% 0`, `MIN / -1`, `MIN % -1`,
  `ilog*` of 0 or less, signed `isqrt` below 0, `div_ceil(0)`,
  `next_multiple_of(0)`.

`cfg(overflow_checks)` is unstable (rust-lang/rust#111466), and
`debug_assertions` is independent of `overflow-checks`.

## Decision

- **Two keys.** `panic_at` stays as ADR 0028 has it. A new wrapper-wide key
  `enforcement = lax | invariant | strict`, default `invariant`, decides who
  checks what, and when:
  - `lax`: rustc's checks are left to rustc, as the build configures them.
    Typekin's own checks on infallible paths run only when `debug_assertions` is
    on.
  - `invariant`: rustc's checks are left to rustc. Typekin's own checks always
    run.
  - `strict`: typekin assumes rustc checks nothing, overflow and `/ 0` included.
    It checks every precondition itself, before the operation, in every build,
    and its own checks always run.

  The 2026-11-08 value `total` is `panic_at = nothing` (the earlier one-key
  design is superseded, see Rejected alternatives).

- **The two tables:**

  | `panic_at`   | Validation | `sequential` overflow | `/ 0`, `MIN / -1` | Overflow, shift ≥ BITS |
  |--------------|------------|-----------------------|-------------------|------------------------|
  | `anything`   | panics     | panics                | panics            | panics                 |
  | `arithmetic` | `Err`      | `Err`                 | panics            | panics                 |
  | `overflow`   | `Err`      | `Err`                 | `Err`             | panics                 |
  | `nothing`    | `Err`      | `Err`                 | `Err`             | `Err`                  |

  Where a failure panics, `enforcement` decides who checks it:

  | Failure that panics                      | `lax`                        | `invariant`                  | `strict`                   |
  |------------------------------------------|------------------------------|------------------------------|----------------------------|
  | validation, `sequential` overflow        | typekin, debug builds only   | typekin, every build         | typekin, every build       |
  | `/ 0`, `MIN / -1` (class A)              | rustc, every build           | rustc, every build           | typekin first, every build |
  | overflow, shift ≥ BITS (class B)         | rustc, per `overflow-checks` | rustc, per `overflow-checks` | typekin first, every build |

  A failure reported as `Err` is always checked by typekin, in every build,
  whatever `enforcement` says.

- **Separate axes.** The profile decides what overflow means, `enforcement` who
  checks it, `panic_at` whether a failure is a panic or an `Err`. `sequential`'s
  overflow check is a typekin check, so `lax` guards it where it panics. No
  setting contradicts a profile; profiles as presets of the level (decided
  2026-11-06) are dropped. At `panic_at = anything`:

  | Profile                         | `lax`                                                                    | `invariant`             | `strict`                                  |
  |---------------------------------|--------------------------------------------------------------------------|-------------------------|-------------------------------------------|
  | `int` (and `point`, `limit`)    | `lhs + rhs`; validation in debug builds                                  | `lhs + rhs`; validation | `checked_add` → failure; validation       |
  | `sequential`, `counter`         | `if cfg!(debug_assertions) { checked_add → failure } else { lhs + rhs }` | `checked_add` → failure | `checked_add` → failure                   |
  | `circular`, `delta`, `wrapping` | `wrapping_add`                                                           | `wrapping_add`          | `wrapping_add`                            |
  | `int`, `/`                      | `lhs / rhs`                                                              | `lhs / rhs`             | `checked_div` → failure                   |
  | wrapping profiles, `/`          | `wrapping_div`; rustc panics on 0                                        | same                    | `rhs == 0` → failure, else `wrapping_div` |

  Below `anything`, `compute` already emits the reporting column (`reported`);
  `strict` adds check-first forms only for the classes that still panic.

- **Cross-key rules.** `lax` beside `panic_at` below `anything` is an error,
  reported at `enforcement`: every validation there is a reported failure, so
  `lax` would guard nothing. `strict` beside `panic_at = nothing` is accepted
  and expands as `invariant` does. Both confirmed 2026-11-28.

- **`MIN` needs no code of its own.** rustc catches `MIN / -1` and `MIN % -1` in
  every build; `-MIN`, `abs(MIN)` and `MIN * -1` are class-B overflow.
  `checked_*` return `None` for `/ 0` and `MIN / -1` alike, so one `checked_*`
  per operation covers both at `strict` and wherever `panic_at` reports.
  `MIN % -1` is a failure, as in rustc and `checked_rem`.

- **`strict` checks first, per operation:** `checked_*` for `+ - *`, `/ %`
  (`int`, `sequential`), `Neg`, `abs`, `pow`, signed `isqrt`, `ilog*`,
  `*_euclid`, `next_power_of_two`, `next_multiple_of`; `rhs == 0` first for
  wrapping `/ %`, `div_ceil`, `saturating_div` and the
  `{wrapping,overflowing}_{div,rem}{,_euclid}` forwards; for `usize` shift
  amounts `rhs > u32::MAX` → failure, then `checked_sh*`; `n < BITS` first for
  the nightly `funnel_*`; `Step::forward_checked` → failure (ADR 0037). The
  `strict_*` forwards become `checked_*` with a typekin failure. A failure
  panics with the existing `Failure::Arithmetic` or `Failure::Overflow` literal
  (ADR 0035); no new message. Operations that cannot panic (bitwise,
  `wrapping_*` and `saturating_*` without division, `rotate_*`, `abs_diff`, …)
  are unchanged; validation still applies.

- **What `lax` guards:**
  - guarded, debug builds only: validation on infallible paths (operators,
    `Neg`, `core_int` forwards, `_result_or_panic`, friend `Make`/`of`, `map`,
    `default_or_panic`, `counter`'s `next`) and `sequential`'s overflow check;
  - never guarded: every fallible API (`checked_*`, `try_make`, `try_map`,
    `try_of`, `_or_err`, `saturating_next`, parsing, Serde, literal macros),
    zero in `NonZero` storage, a NaN-free float's NaN rejection, and
    compile-time checks;
  - the guard is an assertion, not a failure: `_or_panic` takes `_proven`'s
    shape, a `Check` that emits `debug_assert!` with the guarded check's own
    `Failure` literal, then constructs. Regular forms keep returning `T`;
  - emitted with `cfg!(debug_assertions)`, not `#[cfg]`, so both branches
    type-check. `cfg!` expands in the declaring crate and follows its settings.

  A `lax` value can lie outside its domain in release. That is not UB, since
  `lax` forces `unsafe_code = deny` (explicit `allow` beside `lax` is an error,
  ADR 0039), so generated code calls no `unsafe`, but domain-derived facts
  (float query constants, closure-proof results) can be wrong. Hence a `lax`
  type publishes no `Within` form and no 8-bit table, and its constants give
  `lax` as the reason: `Within` from a `lax` source, the typekin-domain
  annotation on a `lax` friend (ADR 0040), and a packed window narrower than a
  `lax` field's raw type fail to compile.

- **Proof policy**, at `panic_at = anything`, per (arithmetic, `enforcement`):
  `sequential` and `counter` → `Checked`; `int` at `strict` → `Checked`; `int`
  at `lax`/`invariant` → `Wrapping`; wrapping profiles → `Wrapping`. `lax` uses
  `invariant`'s policy. Today's `closure_policy` is the `invariant` column.

- **Scope.** Floats accept every value; rustc's float arithmetic never panics,
  so `strict` acts as `invariant`. Bitflag accepts the key at the root and
  forwards it to its nested value type, which rejects its own, as with `konst`.
  Text accepts it since 2026-11-29 (ADR 0021 amendment 2026-11-29: `lax` guards
  panicking ingress, `strict` prechecks indices with `Failure::TextIndex`); a
  `lax` text publishes no domain. Packed accepts `enforcement` and ignores it, a
  deliberate exception to the targeted diagnostic rule. The key is wrapper-wide,
  not per facet: validation is one function per wrapper.

- **Default API.** At `invariant` and `panic_at = anything` a regular form
  returns `T` and panics on failure, as today, so a wrapper behaves on the
  surface as its raw value does.

- **Answered: a `lax` field of a packed record (2026-11-28)** is read through a
  path whose check `lax` guards, so in release the stored value comes back
  unchanged, like its raw value.

## Answered questions

- **Overflow at `invariant` (answered 2026-11-28).** `invariant` with no
  overflow proven keeps `lhs + rhs`: `invariant` leaves rustc's checks to rustc.

## Rejected alternatives

- **One key whose values also decide panicking** (four values, `total`
  included). Superseded by the two keys: `panic_at` already decides which
  failures become `Result`, and does so by omitting forms rather than changing
  signatures.
- **Levels `typekin | core | none`** (2026-11-06). `none` (wrapping everywhere)
  was dropped: wrapping is what a profile means, not a check level.
- **Profiles as presets of the level, an error when contradicted** (2026-11-06).
  Profiles describe numbers; who checks is a separate axis.
- **Keying `lax` on `overflow-checks`.** `cfg(overflow_checks)` is unstable;
  `lax` keys on `debug_assertions`, and no setting reads `overflow-checks`.
- **`#[cfg(debug_assertions)]` guards.** `cfg!` keeps both branches type-checked
  in every build.
- **Guarding NaN rejection under `lax`.** `Eq`, `Ord` and `Hash` rest on it.

## Consequences

- Overturns the 2026-11-06 decision against cfg guards through `lax`; the one
  against a debug-only shortcut holds for `invariant` and `strict`. The rule
  that proofs never remove rustc's checks is overturned for `strict`. The rule
  that a value is always valid holds at `invariant` and `strict` only.
- At `strict`, `int` and `sequential` arithmetic emit the same checks; the
  profiles still differ in preset flags.
- README's "The Catch" recipe (`cfg(not(debug_assertions))` validators) becomes
  `enforcement = lax`, subject to the user's approval of README edits.
- Implementation: a `Key` row, an `Enforcement` enum with one name table, a
  `WrapperWide` field and its `validate()`; the value is an input of
  `Maker::compute` and of the `Check` that construction receives (ADR 0033).
- Configuration (done): `Key::Enforcement`, `integral_cfg::Enforcement`,
  `WrapperWide::enforcement` (value and span) and `WrapperWide::validate()` (at
  the value). Integral, float and the fixed-profile entry points accept the key;
  bitflag accepts it at the root and `embed` forwards it to the value type.
  `REJECTIONS` rejects it at the key in bitflag's `integral = [..]`
  (`Site::Nested`), in facets (`Site::Facet`) and, until 2026-11-29, in `text`
  (`Site::Text`); `packed` parses and ignores it. The ADR 0021 amendment of
  2026-11-29 lifted the text rejection.
- Code generation (done):
  - `Maker::compute` (`src/integral_compute.rs`) reads the value through
    `WrapperWide::enforcement()`. `panicking` writes every operator that may
    panic: `strict` calls `int`'s `checked_*` first (`fail_on_none`, the
    `Arithmetic` literal) and tests a wrapping division's divisor; `lax` puts
    `sequential`'s `checked_*` behind `cfg!(debug_assertions)`, the raw operator
    otherwise. `reported` leaves to `panicking` only the classes `panic_at` lets
    panic, so `strict` beside `nothing` expands as `invariant`. `step_or_panic`
    does the same for `Step::forward`/`backward`, `next` goes through
    `panicking`.
  - The `core_int` rows carry `Panics::Twin(checked twin)`, `RhsZero`,
    `AmountPastBits` or `Unchecked` (float `clamp`); `forward_call` tests first
    at `strict`. `isqrt`'s twin exists only for signed types, so unsigned
    `isqrt`, which cannot panic, calls the plain function.
  - `sequential`'s shift checks the `usize` amount first at every level
    (`checked`), which fixes amounts above `u32::MAX` being truncated (2^32 + k
    shifted by k on 64-bit targets instead of panicking).
  - `lax`: `Maker::construction` turns `Check::Validate` beside
    `OnInvalid::Panic` into `Check::Guarded`,
    `if cfg!(debug_assertions) && !(valid) { panic }`, keeping a NaN-free
    float's `is_nan` test in every build (`lax_check`). That covers `_or_panic`
    (operators, friend `Make`/`of`), `_result_or_panic`, `default_or_panic` and
    `map`, which now constructs through `construction` instead of unwrapping
    `try_map`. Fallible constructors are not `OnInvalid::Panic` and stay
    unguarded.
  - A `lax` source publishes `Opaque::Lax` instead of a form and no table
    (`source_form`, `within_table`), so `Within` from it and a packed window
    narrower than its raw type fail to compile with that reason. `held()`
    ignores a `lax` domain too: its lossless conversions follow the raw type,
    since release builds hold values outside the domain.
  - A `lax` field of a packed record: every `Within` source publishes
    `__typekin_within_v1_read(raw) -> Option<Self>`, validating as `try_make`
    does but guarded under `lax`; packed getters read wrapper fields through it.
  - Proof policy: `closure_policy` gives `Checked` for `int` at `strict`.

## Sources

- The user's answers of 2026-11-08 and 2026-11-28
- The class A/B probe (throwaway, deleted)
