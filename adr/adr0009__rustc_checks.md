# ADR 0009: Typekin's checks run in every build; rustc's checks stay rustc's

- Status: Accepted (implemented)
- Date: 2026-11-28 (revised 2026-12-10)
- Related: `typekin-macros/src/integral/compute.rs` (`Maker::compute`, `panicking`, `reported`, `check_free`,
  `step_or_panic`, `checked`), `typekin-macros/src/zmachinery/zz_lib.rs` (`Check`, `Validation::construct`, `Failure`),
  `typekin-macros/src/zmachinery/zz_forward.rs` (`Panics`), `typekin-macros/src/integral/float.rs`
  (`float_make_clamped`), `typekin-macros/src/lib.rs` (the crate documentation), `PHILOSOPHY.md` ("Wrapped Values Behave
  Like Their Raw Values by Default"), `typekin-macros/src/ztests/e2e/asm_case_step.rs`,
  `typekin-macros/src/ztests/e2e/machinery/asm.rs`; ADR 0005, ADR 0007, ADR 0008, ADR 0011, ADR 0012, ADR 0014, ADR
  0016, ADR 0018, ADR 0019, ADR 0020, ADR 0021, ADR 0025, ADR 0026, ADR 0027, ADR 0030, ADR 0038, ADR 0040

## Context

Generated integral code runs two kinds of checks. Typekin's own (validation, `sequential`'s checked overflow) say
whether a value belongs to the type. rustc's own (overflow, `/ 0`, shift amounts) say whether an operation has a result,
and follow the build. A probe (stable, `-O`, both `overflow-checks` settings) gives two classes:

- **class B** panics only with `overflow-checks`: overflow, shift ≥ `BITS`, `-MIN`, `MIN.abs()`, `pow`,
  `next_power_of_two`, `next_multiple_of`;
- **class A** panics in every build: `/ 0`, `% 0`, `MIN / -1`, `MIN % -1`, `ilog*` of 0 or less, signed `isqrt` below 0,
  `div_ceil(0)`, `next_multiple_of(0)`.

`cfg(overflow_checks)` is unstable (rust-lang/rust#111466), and `debug_assertions` is independent of `overflow-checks`.

Two questions follow: may typekin's checks follow the build too, dropping out of release builds as overflow checks do,
and should typekin take over rustc's checks, to run them in every build or word them in its own messages? A wrapper
should behave on the surface as its raw value does, and stay as fast as plain Rust (PHILOSOPHY.md).

## Decision

### Typekin's checks run in every build

- Validation runs on every path, in every build: ingress (`make`, `of`, `try_make`, friends, parsing, Serde, literal
  macros), operators, `Neg`, the `core_int` forwards, `_result_or_panic`, `map`, `default_or_panic`, and the counter's
  `next`. So does `sequential`'s overflow check (`checked_*`, failing with the `Overflow` literal, ADR 0007). No key,
  `cfg`, or Cargo feature turns them off or makes them debug-only, so every value is valid in every build.
- A typekin check leaves the code only where a proof shows it cannot fail: closure proofs (`_proven`, `check_free`, ADR
  0005), `Within` sources (`_within`, ADR 0026), and saturating results (ADR 0016). The `debug_assert!` left behind
  (`Check::DebugOnly`) tests the proof, not the value.
- Float `make_clamped` builds a value that is valid by construction, so its validation runs only in debug builds; its
  NaN test runs in every build (`Check::Guarded`), since NaN has no nearest member and `Eq`, `Ord`, and `Hash` rest on
  its absence (ADR 0004, ADR 0027).

### rustc's checks stay rustc's

Typekin emits the operation plain Rust would and leaves rustc's checks where rustc puts them, with rustc's messages:

+------------------------------------------+----------------------------------------------------------------------+
| Failure                                  | Who checks, and when                                                 |
+==========================================+======================================================================+
| validation, `sequential` overflow        | typekin, every build                                                 |
+------------------------------------------+----------------------------------------------------------------------+
| overflow, shift ≥ `BITS` (class B)       | rustc, per `overflow-checks`: a panic in debug builds, a wrap in     |
|                                          | release builds unless the release profile sets it                    |
+------------------------------------------+----------------------------------------------------------------------+
| `/ 0`, `MIN / -1` (class A)              | rustc, every build                                                   |
+------------------------------------------+----------------------------------------------------------------------+
| a text index outside the text or inside  | `String`, every build                                                |
| a character                              |                                                                      |
+------------------------------------------+----------------------------------------------------------------------+

For `+` and `/`, by profile (ADR 0014):

+----------------------------------------+------------------------------------------------------------------------+
| Profile                                | Emitted                                                                |
+========================================+========================================================================+
| `int` (and `point`, `limit`)           | `lhs + rhs`, `lhs / rhs`; validation                                   |
+----------------------------------------+------------------------------------------------------------------------+
| `sequential`, `counter`                | `checked_add` → `Overflow`; validation                                 |
+----------------------------------------+------------------------------------------------------------------------+
| `circular`, `delta`, `wrapping`        | `wrapping_add`; `wrapping_div`, which rustc checks for 0               |
+----------------------------------------+------------------------------------------------------------------------+
| `saturating`                           | `saturating_add` clamped to the domain; division by 0 panics as        |
|                                        | division does (ADR 0016)                                               |
+----------------------------------------+------------------------------------------------------------------------+

- Typekin adds no precheck before an operation rustc checks and no message for it. An `int` type's `Step::forward`
  follows the primitive's own (ADR 0019), and the forwards call the primitive function, which panics as it does
  (`Panics`).
- `sequential`'s shift tests a `usize` amount above `u32::MAX` first, so such an amount fails instead of being truncated
  (2\^32 + k shifted by k on 64-bit targets): that check is `sequential`'s own, not rustc's.
- Float arithmetic never panics in rustc; float results are validated.

### Stricter handling

None is a key; each is a choice the caller already has:

- `overflow-checks = true` in the release profile, crate- or package-wide: generated code compiles in the user's crate
  and follows it;
- the `checked` profile (ADR 0008): every failure, overflow and `/ 0` included, is reported as `Err`, checked by typekin
  in every build;
- `sequential` (checked `+` and `-`, failing with typekin's `Overflow` literal);
- the `checked_*` form of every operation that can fail, on every type (ADR 0021).

### Default API

Without `checked` a regular form returns `T` and panics on failure, so a wrapper behaves on the surface as its raw value
does, and every value is valid.

## Evidence

- The class A/B probe above (throwaway, deleted) fixed which failures follow `overflow-checks`.
- The assembly fixture crate builds without debug assertions and with `overflow-checks = false` (ADR 0040).
  `asm_case_step.rs` compares an `int` type's `Step::forward` with the primitive's, which wraps there.

## Rejected alternatives

- **A key `enforcement = lax | invariant | strict`**, default `invariant`, the behavior above. Implemented first and
  removed (`c4e62dc`); beside the reporting key it formed a 3 × 2 grid of behaviors. The default must stay as fast as
  plain Rust, which it is without the other two levels, and stricter overflow handling stays possible without them:
  - **`lax`** ran typekin's checks on paths that panic only with debug assertions
    (`if cfg!(debug_assertions) && !(valid) { panic }`), replacing hand-written `cfg(not(debug_assertions))` validators.
    A release build could then hold a value outside its domain, so everything that rests on the domain had to step
    aside: a `lax` type published no domain (`WITHIN_LAX`, a text's `TEXT_LAX`) and could be no `Within`, `typekin`, or
    `Rescale` source; its lossless conversions followed the raw type; it got no enum storage and no proofs; it forced
    `unsafe_code = deny` (an explicit `allow` was an error); and it was an error beside reporting, which left it nothing
    to guard. That is a second kind of type with its own exclusions in proofs, storage, friends, and the runtime,
    against "every value is valid".
  - **`strict`** assumed rustc checks nothing and prechecked every class-A and class-B failure itself, in every build,
    with typekin's messages: `checked_*` per operation, `rhs == 0` before a wrapping division, `n < BITS` before the
    funnel shifts, text index prechecks with a message of their own, and the runtime's `TextEdit::STRICT` and
    `Messages::text_index`. Its only effect beyond rustc's checks was a per-type panic on release-build overflow with
    typekin's message, which `overflow-checks`, the `checked` profile, and `sequential` cover; the precheck machinery
    and its messages stayed only for that. Keeping `strict` alone was rejected for the same reason. It also kept the
    unsafe form U4 alive (ADR 0011): nothing else divides under checked arithmetic.
- **One setting for who checks and what reports** (four values, `total` among them). Reporting omits forms rather than
  changing signatures, a choice about the API the `checked` profile makes (ADR 0008); `total` is that profile.
- **Levels `typekin | core | none`.** `none` (wrapping everywhere) is what a profile means, not a check level.
- **Profiles as presets of a check level, an error when contradicted.** Profiles describe numbers; who checks is rustc's
  per the build, or typekin's where the profile's arithmetic is typekin's (`sequential`).
- **Following `overflow-checks` in typekin's own checks.** `cfg(overflow_checks)` is unstable, and `debug_assertions` is
  a different setting; typekin follows `overflow-checks` only by emitting the plain operators rustc checks.

## Consequences

- Default output and cost are those of plain Rust plus validation.
- In a release build without `overflow-checks`, `int` overflow wraps as plain Rust does, and a wrapped result that
  happens to lie in the domain passes validation: `#[typekin::integral(domain = ..=200)] struct Small(u8)` gives
  `200 + 100 == 44`. The value is valid, not right; a type that must not wrap uses `sequential`, `checked`, or
  `overflow-checks`.
- Every integer type's domain holds in every build, so every one can be a `Within`, `typekin`, and `Rescale` source (ADR
  0025, ADR 0026, ADR 0027), use enum storage (ADR 0012), and take the `unsafe` forms (ADR 0011).
- Typekin never removes one of rustc's checks; closure proofs remove typekin's (ADR 0005). LLVM may fold a rustc check
  away where a storage or U1 tells it the hull (ADR 0011, ADR 0012).
- `Maker::compute` has one input about failure, `PanicAt` (ADR 0008, ADR 0020).
