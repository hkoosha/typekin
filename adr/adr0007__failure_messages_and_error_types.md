# ADR 0007: Failure messages and error types

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-10)
- Related: `typekin-macros/src/zmachinery/zz_lib.rs` (`Messages`, `Failure`, `Wording`, `panic_with`, `ErrorChoice`,
  `parse_error`, `reject_needless_error`, `error_derive`, `unit_error`, `Validation`),
  `typekin-macros/src/integral/error.rs`, `typekin-macros/src/text/cfg.rs` (`TextCallback`),
  `typekin-macros/src/zmachinery/zz_hide.rs` (`Envelope::beside`), `typekin-rt/src/zz_gen_messages.rs`,
  `typekin-macros/examples/my_error.rs`, `typekin-macros/src/ztests/e2e/test_messages.rs`,
  `typekin-macros/src/ztests/e2e/test_error.rs`, `typekin-macros/src/ztests/e2e/asm_case_error.rs`; ADR 0008, ADR 0009,
  ADR 0010, ADR 0012, ADR 0013, ADR 0017, ADR 0020, ADR 0024, ADR 0025, ADR 0026, ADR 0029, ADR 0032, ADR 0033, ADR
  0034, ADR 0035, ADR 0036, ADR 0037, ADR 0038, ADR 0040

## Context

A generated panic has to say which wrapper failed and why: a crate with many wrappers otherwise reports `invalid value`
with no type, and `operation overflowed` with no validation. The fallible results returned the bare raw value
(`try_make`, `try_map`, `try_of`), an `Option` of it (operators under the `checked` profile, ADR 0008), or `()`
(`FromStr`, text), so callers had nothing to put behind `?` into `Box<dyn Error>`. Consumers also restated every type's
range in their own words (`retry limit not in 1..=10: 50`, not `RetryLimit: value not in 1..=10`), hand-wrote Serde
impls only to say why a text was rejected, and escaped backticks and quotes wherever a message landed in a quoted log or
JSON field.

Two constraints bound every answer: an error path must stay as cheap as the hand-written one (ADR 0040), and fallible
constructors are `const` (ADR 0010) and `no_std`.

## Decision

### The message format

- Every message typekin generates is `{static}` or `{static}: {context}`. The static part comes first, always; context
  is data, never wording, and only ever appended after a colon and a space. So every `Display` starts with `message()`,
  and `starts_with` matches a failure.

- The static part is `{Type}: {subject} {verdict}`, a string literal built at expansion by `zz_lib::Messages`. The
  subject names the kind of failure (a `zz_lib::Failure` row); the verdict is the validation as written:
  `not in {domain}`, `rejected by {last path segment, ...}`, both, a text literal set, or packed's
  `has unclaimed bits set or an invalid field`.

  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Failure`    | Subject                                                  | Where                                    |
  +==============+==========================================================+==========================================+
  | `Value`      | `value`                                                  | ingress: `make`, `of`, `try_make`'s      |
  |              |                                                          | error                                    |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Result`     | `operation result`                                       | a validated operation result             |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Map`        | `map result`                                             | `map`                                    |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Default`    | `default value`                                          | `with = default_or_panic`                |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Overflow`   | `arithmetic overflow`                                    | checked arithmetic (`sequential`,        |
  |              |                                                          | `next`)                                  |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Arithmetic` | `operation has no result (overflow or division by zero)` | no result; the error's `Arithmetic`      |
  |              |                                                          | variant                                  |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Zero`       | `zero cannot be stored`                                  | `NonZero` storage                        |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Literal`    | `literal`                                                | the literal macro                        |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `Parse`      | `text not`                                               | `FromStr` (`{Type}ParseError`)           |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `TextAdd`    | `text addition result`                                   | text `+`                                 |
  +--------------+----------------------------------------------------------+------------------------------------------+
  | `TextFriend` | `friend value`                                           | text friend construction                 |
  +--------------+----------------------------------------------------------+------------------------------------------+

  `#[track_caller]` gives the line, so all operators of a type share one message. Families add rows of their own,
  explained by their owners: `Unstorable` (ADR 0012), `Version` (ADR 0017), `FlagName`, `FlagValue` (ADR 0028),
  `TextLength`, `TextCharacter` (ADR 0032), `TextParsed` (ADR 0033), `Duration` (ADR 0035), `Syntax`, `HexDigit` (ADR
  0036; a bitflag value's text, ADR 0028). A family may word the checked value itself (`Messages::valuing`:
  `Timeout: millis not in 1..=300000`).

- `FromStr`'s message names both ways to fail: `Delay: text not a u32 or value not in 200..=60000` (`text not a u32`
  alone without validation).

- Examples: `IntervalMs: value not in 200..=60000`, `Ticket: arithmetic overflow`, `SerdeUnit: value not in 0.0..=1.0`.

### Panics are static

- A panic, a const-evaluation panic included, is the static part alone: never formatted at run time, never carrying the
  value or a reason. Formatting would keep a `Display` call (and the value) in every panicking path, which the assembly
  comparisons forbid (ADR 0040), and a panic's message is for the developer, who has the line from `#[track_caller]`.
- Code typekin emits panics with `zz_lib::panic_with`: `::core::panic!` with the literal as its format string, braces
  escaped. `panic!("{}", "literal")` is not equivalent: it keeps a `<&str as Display>::fmt` argument in the code (the
  domain assembly comparison caught it). The invocation carries typekin's edition (`mixed_site`), so the escapes also
  hold in a 2015 or 2018 caller. Code in `typekin-rt` panics with the same literals through `rt::fail` (ADR 0038).
- Panics stay where the operation is: operators panic inside the type's `_or_panic`, not at each call site. `translate`
  (ADR 0020) decides only whether a form panics, never what it says.
- A failure that rustc or `String` checks (overflow under `overflow-checks`, `/ 0`, `MIN / -1`, a text index outside the
  text or inside a character) panics with their own message; typekin words only its own checks (ADR 0009).
- Only code that already returns an error formats: the generated error's `Display`, and the message typekin hands
  `serde::de::Error::custom`, whose `format_args!` costs nothing until the caller formats it.
- Typekin's internal invariant messages (`typekin … violated`) are not failure messages and keep their own form.

### Context

Each segment follows its own `:`, in this fixed order, absent segments left out: (1) the rejected value, by its
`Display` (a raw number, the text a bitflag's or a text's Serde rejection read, the bits of a bitflag value); (2) a text
callback's reason.

+-------------------------------------------------------------------+------------------------------------------------+
| Message                                                           | Context                                        |
+===================================================================+================================================+
| panic (any kind), `message()`                                     | none                                           |
+-------------------------------------------------------------------+------------------------------------------------+
| `Invalid(raw)`'s `Display`                                        | value                                          |
+-------------------------------------------------------------------+------------------------------------------------+
| text error's `Display` (`Rejected(reason)`)                       | reason (the error does not keep the candidate) |
+-------------------------------------------------------------------+------------------------------------------------+
| Serde rejection (integral, float, packed, bitflag value and enum) | value                                          |
+-------------------------------------------------------------------+------------------------------------------------+
| Serde rejection (text)                                            | value, then reason                             |
+-------------------------------------------------------------------+------------------------------------------------+
| literal macro                                                     | the literal's tokens as written                |
+-------------------------------------------------------------------+------------------------------------------------+
| `{Type}ParseError`                                                | none (zero-sized)                              |
+-------------------------------------------------------------------+------------------------------------------------+

`Messages::head` is the static part and `:`, which `Display` and Serde write before their context:
`Delay: value not in 200..=60000: 70000`. A value cannot be formatted in a constant, so the literal macro's context is
the literal's tokens (ADR 0034).

### No quote in typekin's words

The static part, the verdict, the noun, and the separators never contain `'`, `"`, or a backtick, so a message embeds in
a quoted log or JSON field as is. The one exception is a text set's verdict: an unquoted list would be ambiguous (an
empty member, one holding `,`, `{` or `}`), so each member is written in `str`'s `Debug` form, escaped, whatever its
literal's form: `r"a\b"` is written `"a\\b"`. Appended context is the consumer's data and is written verbatim. Bitflag's
Serde `expecting` text follows the rule too. Expansion-time diagnostics and serde's own errors are out of scope.

### Proof failures

The const-evaluation failures of generated proofs (`Within` refutations, packed fit and `non_zero`) are panics of
generated code and follow the format: a static head, the counterexample or reason after `:`, no quote or backtick, e.g.
`Byte not within Positive: value not in 1..: 0`. A refutation's verdict is the target's validation as its own messages
write it. The published `WITHIN_NO_FORM` reasons and the expansion-time refutations of primitive `Within` sources use
the same wording. The individual messages are their owners' (ADR 0025, ADR 0026, ADR 0029).

### `noun = "..."` and `message = "..."`

Wrapper-wide keys of integral, its fixed-profile entry points, float, text, packed, duration, bytes, and the bitflag
root, which forwards them to its value type; bitflag's `integral = [..]` rejects them at the key ("noun belongs on the
bitflag root"). A version takes `noun` and rejects `message` (it has no ingress message, ADR 0017).

``` rust
#[typekin::integral(domain = 1..=10, noun = "retry limit", error = RetryLimitError)]
pub struct RetryLimit(u8);

assert_eq!(RetryLimit::try_make(50).unwrap_err().to_string(), "retry limit not in 1..=10: 50");
```

- `noun` replaces `{Type}: value` in the ingress (`Value`) message (`retry limit not in 1..=10`) and `{Type}` in every
  other one (`retry limit: operation result not in 1..=10`, the literal macro's
  `retry limit: literal not in 1..=10: 50`, `{Type}ParseError`'s `retry limit: text not a u8 or value not in 1..=10`).
- `message` replaces the whole static part of the ingress message, including each part-specific ingress rejection of a
  text with several kinds of validation (`Messages::rejection`, ADR 0032). The other messages keep `noun`, or the type's
  name without it, so both may be given.
- Each is a static literal: no placeholders, not blank ("failure message words cannot be empty"), and a quote or
  backtick in it is an error at the literal ("failure messages never contain a quote or a backtick").

### `error = Name`

- `error = ()` is the default. `error = Name` names the error type typekin generates; a path ("one identifier, not a
  path") or another type is an error at the value, and so is a configuration that rejects nothing
  (`reject_needless_error`: no validation and, for numbers, no `checked` profile). Accepted at the integral and float
  roots, the fixed-profile entry points, `text`, `packed`, `duration`, `bytes`, and bitflag's `integral = [..]`.

- **No `Result` grows.** Where the default error carries a value, the enum carries it in the same size; where it is
  `()`, a zero-sized error with one message takes its place:

  +--------------------------------------------------------+--------------------------+-------------------------------+
  | API                                                    | `error = ()`             | `error = Name`                |
  +========================================================+==========================+===============================+
  | `try_make`, `try_map`, `try_of`, friend                | `Result<_, Raw>`         | `Result<_, Name>`             |
  | `Make::try_make`                                       |                          |                               |
  +--------------------------------------------------------+--------------------------+-------------------------------+
  | operators, `Sum`, `Product` under `checked`            | `Result<_, Option<Raw>>` | `Result<_, Name>`             |
  +--------------------------------------------------------+--------------------------+-------------------------------+
  | `FromStr::Err`                                         | `()`                     | `{Type}ParseError`            |
  +--------------------------------------------------------+--------------------------+-------------------------------+
  | text `try_*`, `map`                                    | `Result<_, ()>`          | `Result<_, Name>`             |
  |                                                        |                          | (zero-sized)                  |
  +--------------------------------------------------------+--------------------------+-------------------------------+
  | `try_into_*`, `TryInto`                                | `Result<_, ()>`          | unchanged                     |
  +--------------------------------------------------------+--------------------------+-------------------------------+

- The integral and float enum has `Invalid(Raw)` where there is validation and `Arithmetic` under the `checked` profile
  (`Some(raw)` becomes `Invalid(raw)`, `None` becomes `Arithmetic`, in the same size and with the same branches). Which
  variants exist follows the configuration, not a reachability analysis. Payloads are raw types; no error is generic.

- Every error has `message()`, `const` like `try_make`, returning the static part; `Display` writes `message()`, then
  `:` and the value or reason; and every error implements `core::error::Error`. It derives `Clone`, `Copy`, `Debug`,
  `PartialEq`, and `Eq` as far as its payload allows (`error_derive`: a float payload drops `Eq`, a foreign payload
  drops them all) and never `Hash`.

- The error types are declared beside the item, outside the lint scope where callers could not name them, with the
  item's visibility, and re-exported with it from its hidden module (`Envelope::beside`, ADR 0013). A bitflag value
  type's take the enum's visibility, as the value type does. Bitflag's enum `FromStr` keeps `()`: `error` configures the
  value type.

- A rejected text candidate is dropped; a caller who needs it parses the primitive and calls `try_make`.

- Family-specific variants belong to their owners: text's part errors (`Length`, `Chars`, …; ADR 0032) and
  `Parse(T::Err)` (ADR 0033), a duration's (ADR 0035), bytes' (ADR 0036), and a version's `{Type}Unsupported(Raw)` (ADR
  0017).

### Reasons from text callbacks

- A text `valid` callback may be `check -> Reason`, a `fn(&str) -> Result<(), Reason>` with `Reason: Display`. Typekin
  cannot see a callback's signature, so the reason type is written in the configuration, after the arrow a function
  signature would use; every reason callback of one type names the same type (compared as written), since the error
  carries one. `bool` callbacks may be mixed in. Validation keeps declaration order: the first rejecting callback
  decides.
- With `error = Name`, `Name` is an enum: `Rejected(Reason)`, and `Invalid` where a `bool` callback can reject.
  `message()` is the same for both; `Display` appends the reason. It implements `Debug` (writing the reason by
  `Display`), `Display`, and `core::error::Error`, and derives nothing, so `Reason` needs only `Display`. Every fallible
  text result carries it (`try_make`, `try_from_str`, `map`, `try_push`, …).
- With `error = ()` the error stays `()`; the Serde rejection still appends the reason.
- Panics (`of`, `+`, `with = default_or_panic`) keep the static part.
- This is the one exception to "no `Result` grows": such an error is as large as `Reason` (plus a tag), by the
  consumer's choice of a reason; a text without one keeps the zero-sized error. `parsed`'s `T::Err` is the same
  exception (ADR 0033).
- Integral and bytes `valid` callbacks return `bool`: `-> Reason` there is an error at the arrow ("only `text` callbacks
  name a reason").

### No backtraces

Generated error values capture no `Backtrace` and no origin. They derive `Copy` where their payload allows, have no drop
glue of typekin's, and live in `core`. Code that needs context captures it at its own boundary (`anyhow` converts the
error and captures a backtrace on `?`).

## Evidence

- **Sizes** (`test_error.rs`, module `sizes`): every `Result` keeps the size of the same type without `error`, `NonZero`
  storage included; the zero-sized errors keep the layout of `()`. The rejected shapes, measured on x86-64: `FromStr` as
  an enum with the parse error kind grows `NonZero` storage from 4 to 8 bytes (`u32`); text as `Invalid(String)` from 24
  to 32; `try_into_*` as the enum `u32 → u8` from 2 to 8.

- **Assembly**: `asm_case_error.rs` compares `try_make`, `FromStr` and an operator under the `checked` profile with
  `error = Name` against hand-written code returning the same layouts: identical at opt-levels 1, 2, 3, s and z,
  different at 0.

- **Binary size**, release on stable, with generic messages (`invalid value`) → with the per-type static messages
  (bytes):

  +-----------------------+-----------------+---------------+
  | Example               | `.text`         | `.rodata`     |
  +=======================+=================+===============+
  | `my_u32_stable_const` | 241795 → 241795 | 21892 → 21892 |
  +-----------------------+-----------------+---------------+
  | `my_tcp`              | 241763 → 241763 | 21940 → 21940 |
  +-----------------------+-----------------+---------------+
  | `my_packed`           | 243363 → 243363 | 22052 → 22052 |
  +-----------------------+-----------------+---------------+
  | `my_flag`             | 247731 → 247731 | 22332 → 22332 |
  +-----------------------+-----------------+---------------+
  | `my_f64`              | 262518 → 262518 | 24780 → 24780 |
  +-----------------------+-----------------+---------------+
  | `my_text`             | 251747 → 251747 | 26940 → 27044 |
  +-----------------------+-----------------+---------------+

  Only literals of panics that survive optimization are linked; `my_text`'s addition panic grows by its longer message.

- **Backtraces**: a throwaway crate (stable, release, x86-64, `debug = 1`) declared `Even(u32)`, whose `try_make`
  returned `Result<Even, u32>` or `Result<Even, (u32, Backtrace)>`; the probe called `.ok()` on the result, as
  `checked_*` would.

  +-------------------------------------------+---------+
  | Case                                      | ns/call |
  +===========================================+=========+
  | `Result<_, u32>`, 50% errors              | 1.0     |
  +-------------------------------------------+---------+
  | Backtrace, never errors                   | 1.5     |
  +-------------------------------------------+---------+
  | Backtrace, 50% errors, backtraces off     | 4.3     |
  +-------------------------------------------+---------+
  | Backtrace, 50% errors, `RUST_BACKTRACE=1` | 640     |
  +-------------------------------------------+---------+
  | Same, 40 frames deeper                    | 2,580   |
  +-------------------------------------------+---------+
  | Capture plus `Display` of the backtrace   | 31,500  |
  +-------------------------------------------+---------+

  - `Result<Even, u32>` is 8 bytes; `Backtrace` is 48, so the result becomes 56, does not fit in registers, and is
    returned through memory.
  - Without a backtrace the probe compiles to `mov; not; and; ret`. With one it has about 30 instructions: a stack
    frame, a 48-byte copy, a call to `Backtrace::capture`, and `drop_glue::<Backtrace>`.
  - The capture survives `.ok()`: it is an opaque call with side effects, so LLVM cannot remove it when the caller
    discards the error. Every failed `checked_add` would capture a backtrace.
  - `RUST_BACKTRACE=""` enables capture; std treats only `"0"` as off.

## Rejected alternatives

- **One message per operator.** `#[track_caller]` already names the line.
- **Reporting which conjunct failed, or splitting `Arithmetic`.** Either adds a comparison to every validation.
- **`&'static str` of the message in the enum.** It doubles the payload; `message()` matches on the variant instead.
- **The value (or a reason) in panics.** It adds run-time formatting and a `Display` call to every panicking path; the
  value is available from the error types and Serde, which callers format anyway.
- **The value in the middle of `Display`** (`Delay: value 70000 not in …`, the first format). It defeated prefix
  matching; context only follows the static part.
- **Quoting typekin's words** (`` Port: `0` not in 1..=1023 ``, the first literal-macro format). Every embedding in a
  quoted field had to escape them.
- **A placeholder in `message`** (`"{value} is too many retries"`). It puts context before the static part and makes
  typekin format consumer text.
- **Rejecting `noun` and `message` together.** They word different messages, so both together are meaningful.
- **`noun` in bitflag's `integral = [..]`.** Wrapper-wide settings live on the bitflag root (`konst`, `unsafe_code`,
  `rt_path`), which the consumer names; its value type is generated.
- **The enum for `try_into_*`.** It grows `u32 → u8` from 2 to 8 bytes, and a zero-sized error with one message per
  wrapper could not name the target.
- **A caller-supplied or crate-wide error type.** Callers combine errors with their own `From` impls, where call-site
  context also belongs.
- **Inferring the reason type** from the callback's signature: a proc macro cannot see it, and an `impl Display` return
  cannot be stored.
- **A boxed or stringified reason** (`Box<dyn Display>`, `String`): an allocation for every rejection and a lost type.
- **One variant per reason callback.** It needs generated variant names and lets one type carry several reason types;
  one reason type per text type covers several checks explaining themselves alike.
- **Capturing a `Backtrace` on every `Err`.** Besides the measured cost: `Backtrace::capture()` is not a `const fn`,
  while `try_make`, `try_into_*`, and `TryInto` are `const` (ADR 0010), and literal macros and `Within` tables need
  that; it is `std` only, while generated code uses `::core`; it is neither `Copy` nor `Clone` and has drop glue; and
  the assembly comparison against hand-written code would fail on every path returning `Err`.
- **Capturing a backtrace on panic paths.** Not needed: under `RUST_BACKTRACE` the panic hook prints one, and the
  panicking forms are `#[track_caller]`.
- **A `#[track_caller]` constructor storing `&'static Location<'static>` in the error.** It is `const`-compatible and
  has no drop glue, but grows `Result<Self, (u32, &Location)>` past 16 bytes, which x86-64 SysV returns through memory,
  against "no `Result` grows".

## Consequences

- A failure is matched with `starts_with(error.message())`, or by variant, and embedded in logs without escaping.
- `Validation::construct` emits no invalid branch when there is nothing to check, so an unvalidated wrapper with
  `error = Name` never names a missing `Invalid` variant.
- Serde's `Deserialize` rejects with the type's ingress literal and the value (`SerdeUnit: value not in 0.0..=1.0: 3`)
  through `Error::custom` for integral, float, packed, text, and bitflag value types (ADR 0037).
- Errors carry no origin; callers that want one capture it themselves.
- Changing a message changes the tests that pin it (`test_messages.rs`) and the checked-in expansions.
