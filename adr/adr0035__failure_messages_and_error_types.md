# ADR 0035: Failure messages and the opt-in error types

- Status: Accepted
- Date: 2026-11-28
- Related: `arena/PLAN_ERROR_MSG.md`, `master@23254e2:PLAN_1.md` L31 and L32,
  ADR 0019 (assembly verification), ADR 0021 (text model), ADR 0026 (no
  backtraces in errors), ADR 0028 (`panic_at`), ADR 0033 (operation model)

## Context

Generated panics said what failed in general terms (`invalid value`,
`operation overflowed`) without the type or its validation, and the fallible
results returned the bare raw value (`try_make`, `try_map`, `try_of`), an
`Option` of it (operators below `panic_at = anything`), or `()` (`FromStr`,
text). Callers had nothing to put behind `?` into `Box<dyn Error>`, and a panic
in a crate with many wrappers did not say which one failed.

## Decision

### Layer 0: one message per type and kind (default)

- A message is `{Type}: {subject} {verdict}`, a string literal built at
  expansion (`zz_lib::Messages`). The subject names the kind (`zz_lib::Failure`:
  `value`, `operation result`, `map result`, `default value`,
  `arithmetic overflow`, `zero cannot be stored`, `text addition result`,
  `friend value`); the verdict is the validation: `not in {domain as written}`,
  `rejected by {last segment, ...}`, both, a text literal set, or packed's
  `has unclaimed bits set or an invalid field`. `#[track_caller]` already gives
  the line, so operators share one message (D1).
- Panics stay where they were: operators panic inside `_or_panic`, so a custom
  `_or_panic` still intercepts them. `translate` only decides whether a form
  panics (`Translation::Unwrap` lost its message).
- The literal macro's compile-time error uses the same builder:
  ``Port: `0` not in 1..=1023``.
- A panic is `::core::panic!` with the literal as its format string, braces
  escaped, never formatted at run time and never carrying the value.
  `panic!("{}", "literal")` is not equivalent: it keeps a
  `<&str as Display>::fmt` argument in the code (the domain assembly comparison
  caught it). The invocation carries typekin's edition (`mixed_site`), so the
  escapes also hold in a 2015 or 2018 caller.

### Layer 1: `error = Name` (opt-in)

- `error = ()` stays the default. `error = Name` names the generated error; a
  path or another type is an error at the value, and so is a configuration that
  rejects nothing (no validation and, for numbers, `panic_at = anything`).
  Accepted at the integral and float roots, the fixed-profile entry points,
  `text`, `packed`, and bitflag's `integral = [..]`.

- **No return type grows (D8).** Where today's error carries a value, the enum
  carries it in the same size; where it is `()`, a zero-sized error with one
  message takes its place:

  | API | `error = ()` | `error = Name` |
  |---|---|---|
  | `try_make`, `try_map`, `try_of`, friend `Make::try_make` | `Result<_, Raw>` | `Result<_, Name>` |
  | operators, `Sum`, `Product` below `anything` | `Result<_, Option<Raw>>` | `Result<_, Name>` |
  | `FromStr::Err` | `()` | `{Type}ParseError` |
  | text `try_*`, `map` | `Result<_, ()>` | `Result<_, Name>` (zero-sized) |
  | `try_into_*`, `TryInto` | `Result<_, ()>` | unchanged (D2c) |

- The enum has `Invalid(Raw)` where there is validation and `Arithmetic` below
  `panic_at = anything`; which variants exist follows the configuration, not a
  reachability analysis (D2e). `message()` is `const` like `try_make` and
  returns the Layer 0 literal; `Display` writes the two literals around the
  value; every error implements `core::error::Error`. None is generic: payloads
  are raw types.

- The error types are emitted beside the item, outside the lint scope where
  callers could not name them, with the item's visibility, and re-exported under
  `hide_in` (`Envelope::beside`). The bitflag value type's are `pub`, as the
  value type is.

- A rejected text candidate is still dropped (D3); a caller who needs the
  rejected value parses the primitive and calls `try_make`.

## Evidence

- Sizes (tests pin them, `test_error.rs::sizes`): every `Result` keeps the size
  of the same type without `error`, `NonZero` storage included; the zero-sized
  errors keep the layout of `()`. The rejected shapes, measured on x86-64:
  `FromStr` as an enum with the parse error kind grows `NonZero` storage from 4
  to 8 bytes (`u32`); text as `Invalid(String)` from 24 to 32; `try_into_*` as
  the enum `u32 → u8` from 2 to 8.

- Assembly: `asm_case_error.rs` compares `try_make`, `FromStr` and an operator
  below `anything` under `error = Name` with hand-written code returning the
  same layouts: identical at opt-levels 1, 2, 3, s and z, different at 0.

- Binary size, release on stable, before and after Layer 0:

  | Example | `.text` | `.rodata` |
  |---|---|---|
  | `my_u32_stable_const` | 241795 → 241795 | 21892 → 21892 |
  | `my_tcp` | 241763 → 241763 | 21940 → 21940 |
  | `my_packed` | 243363 → 243363 | 22052 → 22052 |
  | `my_flag` | 247731 → 247731 | 22332 → 22332 |
  | `my_f64` | 262518 → 262518 | 24780 → 24780 |
  | `my_text` | 251747 → 251747 | 26940 → 27044 |

  Only literals of panics that survive optimization are linked; `my_text`'s
  addition panic grows by its longer message.

## Rejected alternatives

- **One message per operator.** `#[track_caller]` already names the line.
- **Reporting which conjunct failed, or splitting `Arithmetic`.** Either adds a
  comparison to every validation (D2a, D2b).
- **`&'static str` in the enum.** It doubles the payload; `message()` matches on
  the variant instead (D2d).
- **The bad value in panic messages.** Formatting at run time; only `Display`
  writes the value, and only when the caller formats (D2f).
- **The enum for `try_into_*`.** It grows `u32 → u8` from 2 to 8 bytes, and a
  zero-sized error with one message per wrapper could not name the target.
- **A caller-supplied or crate-wide error type.** Callers combine errors with
  their own `From` impls, where call-site context also belongs.

## Consequences

- `Validation::construct` emits no invalid branch when there is nothing to
  check, so an unvalidated wrapper with `error = Name` never names the missing
  `Invalid` variant; unvalidated expansions lost a dead `if true`.
- Serde's `Deserialize` rejects with the type's `Value` literal
  (`SerdeUnit: value not in 0.0..=1.0`) through `Error::custom`, for integral,
  float, packed, text and bitflag value types (2026-11-28; it said
  `invalid value` before). It carries no value, like the panics.
- Bitflag's enum `FromStr` keeps `()`: `error` configures the value type.

## Amendment 2026-11-28: `master@23254e2:PLAN_1.md` (implemented)

- `strict`'s integer prechecks panic with the existing `Failure::Arithmetic` and
  `Failure::Overflow` rows, and the `lax` guard asserts with the literal of the
  check it guards; no new message for integers (ADR 0036).
- Text deviates from this: `strict` text index prechecks (`try_insert`,
  `try_insert_str`, `try_replace_range`, `try_truncate`, `try_remove`) panic
  with a new row, `Failure::TextIndex` ("`{Type}`: index outside the text or
  inside a character"), since no existing row describes an index (ADR 0021).

## Sources

- omp session 2026-11-28 (`arena/PLAN_ERROR_MSG.md`, its implementation and the
  measurements above)
