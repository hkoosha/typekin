---
type: governance
title: "Errors and diagnostics"
description: "Failure channels, generated messages and error payloads."
sources:
  - resource: "typekin shared Messages and Failure rows, family error emitters and ADRs 0007–0009"
---
# Errors and diagnostics

## Static messages and context

- Every message typekin generates is `{static}` or `{static}: {context}` (ADR 0007). The static part is a literal built
  at expansion by `machinery::lib::Messages`: `{Type}: {subject} {verdict}`, the subject a `machinery::lib::Failure`
  row and the verdict the validation as written (`not in {domain}`, `rejected by {callbacks}`, both, a text set with
  members in `str` `Debug` form, packed's own). `noun = "..."` replaces `{Type}: value` in the ingress (`Value`) message
  and `{Type}` in the others; `message = "..."` replaces the whole ingress message. Both are type-wide (integral and its
  entry points, float, text, packed, and the bitflag root, which forwards them to its value type). Every runtime panic
  is the static part alone, never formatted and never carrying the value; code typekin emits writes it with
  `machinery::lib::panic_with` (braces escaped, typekin's edition), not `panic!("{}", ..)`, which keeps a formatting
  argument in the code. Code in `typekin-facet` panics with `facet::fail(Self::FAILURE_VALUE)` (and the other
  `FAILURE_*` constants), an `Option::expect` on `None`: core prints the `&str` in its cold `expect_failed`, and the
  call site holds no `Display` (ADR 0038). Context is only appended after `:` (`Messages::head`): the value. The error's `Display` and typekin's Serde rejection append it, and the literal macro appends the
  literal's tokens (`{Type}: literal {verdict}: {tokens}`, a `concat!`). Typekin's words never contain `'`, `"`, or a
  backtick (text set members excepted); a `noun` or `message` holding one is rejected at the key. Proof failures at
  const evaluation (`Within`, packed fit and `non_zero`) follow the same format (`Byte not within Positive: value not in
  1..: 0`). Typekin's internal invariant messages (`typekin … violated`) stay as they are.

## Error types and size

- `error = ()` is the default. `error = Name` (integral, float, the fixed-overlay entry points, `text`, `packed`,
  bitflag's `integral = [..]`) generates the error: an enum with `Invalid(Raw)` where there is validation,
  `Unrepresentable` where a `Make` friend's value may not fit the raw type, and
  `Arithmetic` under `checked` (variants follow the configuration), replacing `Raw` in `try_make`, `try_map`, `try_of`
  and the friend's `try_make`, and `Option<Raw>` in operator results and in `try_of` of such a friend (`Some` is the
  rejected raw value, `None` a value that does not fit; never report the cast result); a zero-sized `{Type}ParseError` as
  `FromStr::Err`; text's own `Name` is zero-sized, except beside several callbacks, declarative constraints, or `parsed`: then an enum
  of what failed (`Length`, `Chars`/`Forbid`/`Case` with the character and its offset, `Parse(T::Err)`, and one variant
  per callback, named after it: `IsShort`), and carrying `T::Err` is the one exception to "no `Result` may grow". `try_into_*` and `TryInto` keep `()`. No `Result` may grow: a payload is never wider than the raw type, and a
  payload-free error is zero-sized. Each error has `message()` (const by `Konsts::TryMake`), `Display` (`message()`, then
  `:` and the value), and `core::error::Error`, derives `Clone`, `Copy`, `Debug`, `PartialEq`, and `Eq` as far
  as its payload allows (a float drops `Eq`, a foreign payload drops them all) and never `Hash`, and is declared beside
  the item (outside the lint scope) and re-exported from the hidden module. A path, another type, or a configuration
  that rejects nothing is an error.
- Name the check that failed without slowing validation down (ADR 0007). A numeric error holds the value, so `Display`
  and `rejected_by()` run the checks again (`Maker::failed_part`, `ValidationCfg::parts`); keep the validation itself one
  condition. They fall back to the whole verdict where every check passes the second time and for a callback naming a
  parameter of a generic type. Several callbacks that need not be `const fn` (`konst = false`) could answer differently
  the second time and shift the blame, so `Display` names only the set or the whole verdict and there is no
  `rejected_by()` (`Maker::tells_callbacks_apart`). Text drops the value, so it records the first failure in validation
  order. Even without a named error, Serde names the check while ordinary fallible construction returns `Err(())`.

## Failure channels

- Typekin's validation runs in every build; rustc's own checks stay rustc's: overflow and shifts past the bit width
  follow Cargo's `overflow-checks`, and `/ 0`, `MIN / -1`, and text index errors panic in every build with rustc's or
  `String`'s message. No key disables type validation (ADR 0009). `sequential` detects overflow in every profile;
  the `checked` overlay reports failures as `Err`. Never infer `overflow-checks` from `debug_assertions`.
- Names state what happens: `_or_panic` panics, `_make` returns `Option`, `try_make` returns `Result`. `checked_op`
  (`checked_add`, …) validates its `Self` result and returns `Option` independently of the `checked` overlay. It
  preserves wrapping arithmetic but tests the primitive checked result without clamping for a saturating operation.
  Paths that skip validation carry a warning word (`_proven`, `_within`), never `trusted`.

For rejected attributes see [configuration](configuration.md). Distinguish [checked operations](../domains/overlays.md#checked-results) from ordinary panic paths. Test failures at the [observable layer](testing.md).
