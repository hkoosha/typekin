# ADR 0033: Parsed text (`parsed = T`)

- Status: Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-10)
- Related: `typekin-macros/src/text/constraints.rs` (`Parsed`), `typekin-macros/src/text/maker.rs` (`make_parsed`,
  `check_owner`), `typekin-macros/examples/my_parsed.rs`, `typekin-macros/src/ztests/e2e/test_parsed.rs`,
  `typekin-macros/src/ztests/e2e/fx_no_std.rs`; ADR 0007, ADR 0010, ADR 0025, ADR 0030, ADR 0031, ADR 0032, ADR 0034

## Context

A frequent text type means "a string that parses as `T`": a socket address, a URL, a host. Consumers validated with
`|s| s.parse::<T>().is_ok()` and then wrote `fn value(&self) -> T` that parsed again behind an `unreachable!`.

## Decision

``` rust
fn nonzero_port(value: &str) -> bool {
    return !value.ends_with(":0");
}

#[typekin::text(parsed = std::net::SocketAddr, valid = nonzero_port, error = BindAddressError)]
pub struct BindAddress(String);

let bind = BindAddress::try_from_str("127.0.0.1:8080").unwrap();
let address: SocketAddr = bind.parsed();
```

- **`parsed = T`** takes a type path (`std::net::SocketAddr`, `u8`); a reference, tuple, or other type form is an error
  at the type ("`parsed` takes the path of a `FromStr` type"). `T: FromStr` and `T::Err: Display` are rustc's to report.
- **Validation** is `<T as FromStr>::from_str(text).is_ok()`, ANDed with the declarative constraints (ADR 0032) and the
  `valid` callbacks, in that order: length and characters first (cheap, and they keep text a parser never sees out of
  it), then parsing, then the callbacks. It combines with `valid` but not with `domain` (ADR 0032).
- **Callbacks keep `&str`.** Typing them `&T` would parse once more per callback or need a second calling convention; a
  callback that wants `T` parses itself. Every text callback has one convention (ADR 0030).
- **`parsed(&self) -> T` re-parses** (name in `TextName`): the wrapper's layout is unchanged (a `#[repr(transparent)]`
  owner), and `T` needs no `Clone`. Validation parsed it, so the `Err` arm is typekin's invariant:
  `typekin parsed text invariant violated`, in the internal message style. It is `#[must_use]` and `#[track_caller]`
  (its body can panic), and never `const`, since `FromStr` is not.
- **Messages** (ADR 0007): the `Failure::TextParsed` row (`text`) with the verdict `not a {T}`, `T` being the type's
  last path segment without generic arguments (no quotes; a lifetime could not slip one in), with `an` before a name
  starting with A, E, I, or O (either case) and before `f32`/`f64`: `BindAddress: text not a SocketAddr`,
  `EvenText: text not an Even`. `Display` of `error = Name` and the Serde rejection append the `FromStr` error's
  `Display`: `BindAddress: text not a SocketAddr: invalid socket address syntax`. The parse rejection's Serde text is
  the error's `Display`, without the rejected string, as the constraint rejections' is (ADR 0032); callback rejections
  keep the value.
- **`error = Name`** gains `Parse(<T as FromStr>::Err)`, like `Rejected(Reason)`: the error derives nothing and writes
  the payload in `Debug` by its `Display`, so `T::Err` needs `Display` only. Such an error is as large as `T::Err` plus
  a tag: the same exception to "no `Result` grows" as a callback's reason (ADR 0007), by the consumer's choice of `T`.
  With `error = ()` the error stays `()`.
- **Panics** keep the static part, never the parse error: `of`, `+`, and `with = default_or_panic` panic with the type's
  composite verdict, `parsed` first: `BindAddress: friend value not a SocketAddr or rejected by nonzero_port`.
- **`Default`**: `#[derive(Default)]` is an error beside `parsed`, whose answer for `""` typekin cannot know at
  expansion ("`Default` cannot be derived with `parsed`; use `with = default_or_panic` …"); `with = default_or_panic`
  parses `""` at run time and panics with `{Type}: default value not a {T}` (ADR 0030).
- **`typekin` friends** never imply `parsed`: a target re-parses a friend's value even when its declarative part is
  implied (ADR 0025). A source with `parsed` publishes only its declarative facts (ADR 0032).
- **Constness** (ADR 0010): `parsed`'s `FromStr` is code the user wrote, so under `konst = read` `try_make` and
  `is_valid` are not `const` beside it, while the reads keep `const`. Typekin never drops `const` because of what
  validation calls: where `try_make` is `const`, the non-`const` `from_str` call fails to compile. For a `&'static str`
  text, whose `try_make` is `const` under `konst = stable` (ADR 0031), typekin reports it at expansion, at the type:
  "`parsed` calls `FromStr`, which is not const, and a `&'static str` text's `try_make` is const under `konst = stable`;
  write `konst = read`". A `parsed` type has no literal macro (ADR 0034).
- **A non-deterministic `FromStr`** is the consumer's problem: `parsed()` panics with the invariant message when a text
  it once accepted no longer parses.

## Rejected alternatives

- **Callbacks on `&T`.** Each would parse again, or callbacks would need a second calling convention.
- **`with = store_parsed`, storing `T` beside the text.** It changes the layout (no `repr(transparent)`, a size per
  `T`), needs `T: Clone` for the generated `Clone`, makes every checked edit parse to refresh it, and puts a second
  value under Serde and `Hash`. A consumer who needs the parsed value often holds a `T`. The flag does not exist, so
  writing it is the usual unknown-flag error.
- **Formatting the parse error in panics.** Panics never carry context (ADR 0007).

## Consequences

- A text that is a parse target is validated once and read back as `T` without an `unreachable!` in consumer code, at
  the cost of a parse per `parsed()` call.
- `parsed` is a text key; other sites report it as unknown.
- `test_parsed.rs` covers the round trip, the error and Serde texts ending in the `FromStr` error, the static `of`
  panic, and `default_or_panic`; the `no_std` alloc case covers `parsed()` with `alloc`.
