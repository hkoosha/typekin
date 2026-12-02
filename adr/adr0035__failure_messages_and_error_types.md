# ADR 0035: Failure messages and the opt-in error types

- Status: Accepted (amended 2026-11-28 and 2026-11-29)
- Date: 2026-11-28
- Related: ADR 0019 (assembly verification), ADR 0021 (text model), ADR 0026 (no backtraces in errors), ADR 0028
  (`panic_at`), ADR 0033 (operation model), ADR 0036 (enforcement)

## Context

Generated panics said what failed in general terms (`invalid value`, `operation overflowed`) without the type or its
validation, and the fallible results returned the bare raw value (`try_make`, `try_map`, `try_of`), an `Option` of it
(operators below `panic_at = anything`), or `()` (`FromStr`, text). Callers had nothing to put behind `?` into
`Box<dyn Error>`, and a panic in a crate with many wrappers did not say which one failed.

## Decision

### Layer 0: one message per type and kind (default)

- A message is `{Type}: {subject} {verdict}`, a string literal built at expansion (`zz_lib::Messages`). The subject
  names the kind (`zz_lib::Failure`: `value`, `operation result`, `map result`, `default value`, `arithmetic overflow`,
  `zero cannot be stored`, `text addition result`, `friend value`); the verdict is the validation:
  `not in {domain as written}`, `rejected by {last segment, ...}`, both, a text literal set, or packed's
  `has unclaimed bits set or an invalid field`. `#[track_caller]` already gives the line, so operators share one
  message.
- Panics stay where they were: operators panic inside `_or_panic`, so a custom `_or_panic` still intercepts them.
  `translate` only decides whether a form panics (`Translation::Unwrap` lost its message).
- The literal macro's compile-time error uses the same builder: ``Port: `0` not in 1..=1023`` (since 2026-11-29:
  `Port: literal not in 1..=1023: 0`, see the amendment).
- A panic is `::core::panic!` with the literal as its format string, braces escaped, never formatted at run time and
  never carrying the value. `panic!("{}", "literal")` is not equivalent: it keeps a `<&str as Display>::fmt` argument in
  the code (the domain assembly comparison caught it). The invocation carries typekin's edition (`mixed_site`), so the
  escapes also hold in a 2015 or 2018 caller.

### Layer 1: `error = Name` (opt-in)

- `error = ()` stays the default. `error = Name` names the generated error; a path or another type is an error at the
  value, and so is a configuration that rejects nothing (no validation and, for numbers, `panic_at = anything`).
  Accepted at the integral and float roots, the fixed-profile entry points, `text`, `packed`, and bitflag's
  `integral = [..]`.

- **No return type grows.** Where today's error carries a value, the enum carries it in the same size; where it is `()`,
  a zero-sized error with one message takes its place:

  | API                                                      | `error = ()`             | `error = Name`                 |
  | -------------------------------------------------------- | ------------------------ | ------------------------------ |
  | `try_make`, `try_map`, `try_of`, friend `Make::try_make` | `Result<_, Raw>`         | `Result<_, Name>`              |
  | operators, `Sum`, `Product` below `anything`             | `Result<_, Option<Raw>>` | `Result<_, Name>`              |
  | `FromStr::Err`                                           | `()`                     | `{Type}ParseError`             |
  | text `try_*`, `map`                                      | `Result<_, ()>`          | `Result<_, Name>` (zero-sized) |
  | `try_into_*`, `TryInto`                                  | `Result<_, ()>`          | unchanged                      |

- The enum has `Invalid(Raw)` where there is validation and `Arithmetic` below `panic_at = anything`; which variants
  exist follows the configuration, not a reachability analysis. `message()` is `const` like `try_make` and returns the
  Layer 0 literal; `Display` writes the two literals around the value (since 2026-11-29: the literal, then `:` and the
  value); every error implements `core::error::Error`. None is generic: payloads are raw types.

- The error types are emitted beside the item, outside the lint scope where callers could not name them, with the item's
  visibility, and re-exported under `hide_in` (`Envelope::beside`). The bitflag value type's are `pub`, as the value
  type is.

- A rejected text candidate is still dropped; a caller who needs the rejected value parses the primitive and calls
  `try_make`.

## Evidence

- Sizes (tests pin them, `test_error.rs::sizes`): every `Result` keeps the size of the same type without `error`,
  `NonZero` storage included; the zero-sized errors keep the layout of `()`. The rejected shapes, measured on x86-64:
  `FromStr` as an enum with the parse error kind grows `NonZero` storage from 4 to 8 bytes (`u32`); text as
  `Invalid(String)` from 24 to 32; `try_into_*` as the enum `u32 → u8` from 2 to 8.

- Assembly: `asm_case_error.rs` compares `try_make`, `FromStr` and an operator below `anything` under `error = Name`
  with hand-written code returning the same layouts: identical at opt-levels 1, 2, 3, s and z, different at 0.

- Binary size, release on stable, before and after Layer 0:

  | Example               | `.text`         | `.rodata`     |
  | --------------------- | --------------- | ------------- |
  | `my_u32_stable_const` | 241795 → 241795 | 21892 → 21892 |
  | `my_tcp`              | 241763 → 241763 | 21940 → 21940 |
  | `my_packed`           | 243363 → 243363 | 22052 → 22052 |
  | `my_flag`             | 247731 → 247731 | 22332 → 22332 |
  | `my_f64`              | 262518 → 262518 | 24780 → 24780 |
  | `my_text`             | 251747 → 251747 | 26940 → 27044 |

  Only literals of panics that survive optimization are linked; `my_text`'s addition panic grows by its longer message.

## Rejected alternatives

- **One message per operator.** `#[track_caller]` already names the line.
- **Reporting which conjunct failed, or splitting `Arithmetic`.** Either adds a comparison to every validation.
- **`&'static str` in the enum.** It doubles the payload; `message()` matches on the variant instead.
- **The bad value in panic messages.** Formatting at run time; only `Display` writes the value, and only when the caller
  formats.
- **The enum for `try_into_*`.** It grows `u32 → u8` from 2 to 8 bytes, and a zero-sized error with one message per
  wrapper could not name the target.
- **A caller-supplied or crate-wide error type.** Callers combine errors with their own `From` impls, where call-site
  context also belongs.

## Consequences

- `Validation::construct` emits no invalid branch when there is nothing to check, so an unvalidated wrapper with
  `error = Name` never names the missing `Invalid` variant; unvalidated expansions lost a dead `if true`.
- Serde's `Deserialize` rejects with the type's `Value` literal (`SerdeUnit: value not in 0.0..=1.0`) through
  `Error::custom`, for integral, float, packed, text and bitflag value types (2026-11-28; it said `invalid value`
  before). It carries no value, like the panics (since 2026-11-29 it appends the value, see the amendment).
- Bitflag's enum `FromStr` keeps `()`: `error` configures the value type.

## Amendment 2026-11-28: check levels (implemented)

- `strict`'s integer prechecks panic with the existing `Failure::Arithmetic` and `Failure::Overflow` rows, and the `lax`
  guard asserts with the literal of the check it guards; no new message for integers (ADR 0036).
- Text deviates from this: `strict` text index prechecks (`try_insert`, `try_insert_str`, `try_replace_range`,
  `try_truncate`, `try_remove`) panic with a new row, `Failure::TextIndex` ("`{Type}`: index outside the text or inside
  a character"), since no existing row describes an index (ADR 0021).

## Amendment 2026-11-29: the message format, your own words, and reasons

### Context

Consumers restated every type's range in their own messages (`retry limit not in 1..=10: 50`, not
`RetryLimit: value not in 1..=10`), and hand-wrote Serde impls only to say why a text was rejected. The value in the
middle of `Display` (`Delay: value 70000 not in …`) defeated prefix matching, and backticks and quotes in typekin's
words had to be escaped wherever a message was embedded in a quoted log or JSON field.

### Decision

- **The format.** Every message typekin generates is `{static}` or `{static}: {context}`. The static part comes first,
  always: the Layer 0 literal (or its wording below), exactly what `message()` returns and what a panic prints. Context
  is data, never wording, and only ever appended: a colon, a space, the context. So every `Display` starts with
  `message()`, and `starts_with` matches a failure.

- **Panics stay static.** A panic, a const-evaluation panic included, is the static part alone, never formatted and
  never carrying the value or a reason. Formatting would keep a `Display` call (and the value) in every panicking path,
  which the assembly comparisons forbid, and a panic's message is for the developer, who has the line from
  `#[track_caller]`. Only code that already returns an error formats: the generated error's `Display`, and the message
  typekin hands `serde::de::Error::custom`, whose `format_args!` costs nothing until the caller formats it.

- **Context per failure kind**, each segment after its own `: `, in this fixed order, absent segments left out:
  1. the rejected value: its `Display` (a raw number, the text read by a bitflag's or a text's Serde rejection, the bits
     of a bitflag value);
  2. a text callback's reason.

  | Message                                                           | Context                                        |
  | ----------------------------------------------------------------- | ---------------------------------------------- |
  | panic (any kind), `message()`                                     | none                                           |
  | `Invalid(raw)`'s `Display`                                        | value                                          |
  | text error's `Display` (`Rejected(reason)`)                       | reason (the error does not keep the candidate) |
  | Serde rejection (integral, float, packed, bitflag value and enum) | value                                          |
  | Serde rejection (text)                                            | value, then reason                             |
  | literal macro                                                     | the literal's tokens as written                |
  | `{Type}ParseError`                                                | none (zero-sized)                              |

  The literal macro's error is `{Type}: literal {verdict}: {tokens}`, still a `concat!` of literals; the value cannot be
  formatted in a constant, so the tokens are its context.

- **No quote in typekin's words.** The static part, the verdict, the noun, and the separators never contain `'`, `"`, or
  a backtick. The one exception is a text set's verdict: an unquoted list would be ambiguous (an empty member, one
  holding `,`, `{` or `}`), so each member is written in `str`'s `Debug` form, escaped, whatever its literal's form:
  `r"a\b"` is written `"a\\b"`. Appended context is the consumer's data and is written verbatim. Bitflag's Serde
  `expecting` text lost its backticks too. Out of scope: expansion-time diagnostics and serde's own errors.

- **Proof failures follow the format.** The const-evaluation failures of generated proofs are panics of generated code,
  so they are in scope: a static head, the counterexample or reason after `: `, no quote or backtick
  (`Byte not within Positive: value not in 1..: 0`, `cannot prove non_zero for Flags: every field admits zero`,
  `Loose uses enforcement = lax and publishes no domain; remove typekin`). A packed field that does not fit appends the
  value after the bits it needs (`…: value needs more than 6 bits: 64`), and a proof that cannot run appends its reason
  (`cannot prove Wide within Narrow: the domain of Wide uses …`). A `Within` refutation's verdict is the target's
  validation as its own messages write it (`value rejected by not_seven: 7`). The published `__TYPEKIN_WITHIN_V1_WHY`
  reasons use the same wording, and so do the expansion-time refutations of primitive `Within` sources, which run the
  same proof (2026-11-29, a follow-up to the first implementation, which had left proofs in their diagnostic style).

- **`noun = "..."` and `message = "..."`** (wrapper-wide keys of integral, its fixed-profile entry points, float, text,
  packed, and the bitflag root, which forwards them to its value type; bitflag's `integral = [..]` and facets reject
  them at the key). `noun` replaces `{Type}: value` in the ingress (`Failure::Value`) message,
  `retry limit not in 1..=10`, and `{Type}` in every other one, `retry limit: operation result not in 1..=10`, the
  literal macro's `retry limit: literal not in 1..=10: 50` and `{Type}ParseError`'s included. `message` replaces the
  whole static part of the ingress message; the other messages keep `noun`, or the type's name without it, so both may
  be given. Each is a static literal: no placeholders, not blank, and a quote or backtick in it is an error at the
  literal.

- **Reasons.** A text callback may be `check -> Reason`, a `fn(&str) -> Result<(), Reason>` with `Reason: Display`.
  Typekin cannot see a callback's signature, so the reason type is written in the configuration, after the arrow a
  function signature would use; every reason callback of one type names the same type (compared as written), since the
  error carries one. `bool` callbacks are unchanged and may be mixed in. Validation keeps declaration order: the first
  rejecting callback decides.
  - With `error = Name`, `Name` is an enum: `Rejected(Reason)`, and `Invalid` where a `bool` callback can reject.
    `message()` is the same for both; `Display` appends the reason. It implements `Debug` (writing the reason by
    `Display`), `Display`, and `core::error::Error`, and derives nothing, so `Reason` needs only `Display`. Every
    fallible text result carries it (`try_make`, `try_from_str`, `map`, `try_push`, …).
  - With `error = ()` the error stays `()`; the Serde rejection still appends the reason.
  - Panics (`of`, `+`, `with = default_or_panic`) keep the static part.
  - **Deviation from "No return type grows".** Such an error is as large as `Reason` (plus a tag), so text's `Result`
    grows beyond the candidate-free zero-sized error for these callbacks only, by the consumer's choice of a reason; a
    callback without a reason keeps the zero-sized error.

- Integral `valid` callbacks stay `bool`: `-> Reason` there is an error at the arrow.

### Rejected alternatives

- **The value in panics.** It adds formatting to every panicking path and is available from the error types and Serde,
  which callers format anyway.
- **A placeholder in `message` (`"{value} is too many retries"`).** It puts context before the static part and makes
  typekin format consumer text.
- **Inferring the reason type** from the callback's signature: a proc macro cannot see it, and an `impl Display` return
  cannot be stored.
- **A boxed or stringified reason** (`Box<dyn Display>`, `String`): an allocation for every rejection and a lost type.
- **One variant per reason callback.** It would need generated variant names and lets one type carry several reason
  types; one reason type per text type covers the case of several checks explaining themselves alike.
- **Rejecting `noun` and `message` together.** They word different messages, so both together are meaningful.
- **The noun in bitflag's `integral = [..]`.** Wrapper-wide settings live on the bitflag root (`enforcement`,
  `unsafe_code`, `hide_in`), which the consumer names; its value type is generated.

### Consequences

- `Messages::around_value` is gone; `Messages::head` is the static part and `: `, which `Display` and Serde write before
  their context.
- Messages and their tests changed: `Display` (`Delay: value not in 200..=60000: 70000`), Serde rejections (`…: 3`), the
  literal macro, and a text set's verdict where a member needs escaping.

## Sources

- omp session 2026-11-28 (the design, its implementation and the measurements above)
