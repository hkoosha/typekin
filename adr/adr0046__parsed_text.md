# ADR 0046: Parsed text (`parsed = T`)

- Status: Implemented
- Date: 2026-11-29
- Related: `src/text_constraints.rs` (`Parsed`), `src/text.rs` (`make_parsed`,
  `rest_conditions`, `parts_error`, `TextName::Parsed`), `src/zz_lib.rs`
  (`Key::Parsed`, `Failure::TextParsed`), `examples/my_parsed.rs`; PLAN.md §2
  P2; ADR 0021, ADR 0035, ADR 0040, ADR 0045

## Context

A frequent text type means "a string that parses as `T`": a socket address, a
URL, a host. Consumers validate with `|s| s.parse::<T>().is_ok()` and then write
`fn value(&self) -> T` that parses again behind an `unreachable!`.

## Decision

- **`parsed = T`**, a type path (`std::net::SocketAddr`, `u8`); a reference,
  tuple, or other type form is an error at the type. `T: FromStr` and
  `T::Err: Display` are rustc's to report.
- **Validation** is `<T as FromStr>::from_str(text).is_ok()`, ANDed with the
  declarative constraints (ADR 0045) and the `valid` callbacks, in that order:
  length and characters first (cheap, and they keep text a parser never sees out
  of it), then parsing, then the callbacks. It combines with `valid` but not
  with `domain` (ADR 0045).
- **Callbacks keep `&str`.** Typing them `&T` would parse once more per callback
  or need a second calling convention; a callback that wants `T` parses itself.
  One convention for every text callback.
- **`parsed(&self) -> T` re-parses** (name in `TextName`): no layout change, the
  wrapper stays a `#[repr(transparent)]` `String`, and `T` needs no `Clone`.
  Validation parsed it, so the `Err` arm is typekin's invariant:
  `typekin parsed text invariant violated`, in the internal message style.
  `#[must_use]` and `#[track_caller]` (its body can panic); not `const`, since
  `FromStr` is not.
- **No `with = store_parsed`.** Storing `T` beside the `String` changes the
  layout (no `repr(transparent)`, a size per `T`), needs `T: Clone` for the
  generated `Clone`, makes every checked edit parse to refresh it, and puts a
  second value under Serde and `Hash`. A consumer who needs the parsed value
  often holds a `T`. The flag is not added, so writing it is the usual unknown
  flag error.
- **Messages** (ADR 0035): a new `Failure::TextParsed` row (`text`) with the
  verdict `not a {T}`, `T` being the type's last path segment without generic
  arguments (no quotes; a lifetime could not slip one in), with `an` before a
  name starting with A, E, I, or O and before `f32`/`f64`:
  `BindAddress: text not a SocketAddr`, `EvenText: text not an Even`. `Display`
  of `error = Name` and the Serde rejection append the `FromStr` error's
  `Display`:
  `BindAddress: text not a SocketAddr: invalid socket address syntax`.
  **Deviation** from ADR 0035's text Serde context ("value, then reason"): the
  parse rejection is the error's `Display` text, without the rejected string, as
  PLAN.md asks ("Serde uses the same text") and as ADR 0045's constraint
  rejections do; the callback rejections keep the value.
- **`error = Name`** gains `Parse(<T as FromStr>::Err)`, like
  `Rejected(Reason)`: the error derives nothing and writes the payload in
  `Debug` by `Display`, so `T::Err` needs `Display` only. Such an error is as
  large as `T::Err` plus a tag: the same deviation from "no `Result` grows" as
  ADR 0035's reasons, by the consumer's choice of `T`. With `error = ()` the
  error stays `()`.
- **Panics** keep the static part: `of`, `+`, and `with = default_or_panic`
  panic with the type's composite verdict, `parsed` first:
  `BindAddress: friend value not a SocketAddr or rejected by nonzero_port`.
- **`Default`**: `#[derive(Default)]` is an error beside `parsed`, whose answer
  for `""` typekin cannot know at expansion; `with = default_or_panic` parses
  `""` at run time and panics with `{Type}: default value not a {T}`.
- **`typekin` friends** never imply `parsed`: a target re-parses a friend's
  value even when its declarative part is implied. A source with `parsed`
  publishes only its declarative facts.
- **Constness**: `try_make` and `is_valid` follow `konst` as before; under
  `konst = nightly` a `parsed` type fails to compile at the non-`const`
  `from_str` call, as a non-`const` callback does (typekin never drops `const`
  because of what validation calls).
- **A non-deterministic `FromStr`** is the consumer's problem: `parsed()` panics
  with the invariant message when a text it once accepted no longer parses.
  Under `enforcement = lax` a release build can also hold text that never parsed
  (panicking ingress is unchecked there), with the same result.

## Rejected alternatives

- **Callbacks on `&T`**: see above.
- **`store_parsed`**: see above.
- **Formatting the parse error in panics**: panics never carry context (ADR
  0035).

## Consequences

- `Key::Parsed` is a text key; other sites report it as unknown.
- `src/e2e/test_parsed.rs` covers the round trip, the error and Serde texts
  ending in the `FromStr` error, the static `of` panic, and `default_or_panic`;
  the `no_std` alloc case covers `parsed()` with `alloc`.
