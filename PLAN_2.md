# PLAN_2: typekin features requested by a downstream consumer

These requests come from a medium-sized application that uses typekin
throughout: about 60 wrappers (`int`, `nominal`, `counter`, `limit`, `point`,
`float`, `text`). Each item below is code the consumer writes by hand today
because typekin does not generate it. The examples are generic stand-ins for
that code.

Follow the repository's own rules (`AGENTS.md`, `PHILOSOPHY.md`, the ADRs). That
means: validation on every ingress, generated diagnostics for unsupported
combinations, e2e tests in `src/e2e`, examples with checked-in expansions, and a
new ADR (or an amendment) for every design decision. The syntax shown here is a
proposal. Where it clashes with an existing convention, the convention wins;
record the deviation in the ADR.

Priority: the gaps (§1) come before the new profiles (§2). Within each section,
items are listed in order of value. G2 (`Within` declared on the source side) is
deferred to `NOT_NOW.md`.

---

## 1. Gaps in existing profiles and features

### G1. `counter`: a `checked_next()` form

**Today.** A counter has `next()` and `saturating_next()`. At
`panic_at = anything`, `next()` panics at the end of the domain. Below that
setting it returns `Result<Self, Option<Raw>>` (`Result<Self, Name>` with
`error = Name`). ADR 0037 gives every operation that can fail a `checked_op()`
form returning `Option<T>`, but `next()` has none, and `saturating_next()` does
not say that it stopped.

**Consequence.** To get a non-panicking increment, consumers switch the whole
wrapper to `panic_at = arithmetic` and add `error = Name`. That changes the
signature of every other operation too. Some then wrap it again in a
hand-written `fn checked_next(self) -> Result<Self, MyError>`.

**Needed.**

- `checked_next(self) -> Option<Self>`, generated wherever `fn_next` is
  generated (`counter`, and other linear profiles with `with = fn_next`). It
  returns `None` past the primitive maximum or the domain, at every `panic_at`
  and `enforcement` setting. It never panics.
- It must be `const` exactly when `next()` is (`konst_value`).
- It is a flag, `fn_checked_next`, beside `fn_next` and `fn_saturating_next`:
  `counter`'s preset turns it on, any linear profile may enable it, circular
  profiles deny it.

**Acceptance.** e2e tests cover:

- `checked_next` at the domain end and at the primitive end;
- a domain with a hole, where the next value is invalid;
- `panic_at = anything` and `panic_at = nothing`;
- `#[typekin::counter(domain = 1..)] struct Rev(u64);` without `panic_at`, where
  `Rev::try_make(u64::MAX).unwrap().checked_next() == None`.

### G3. Failure messages in the consumer's words, and the domain as data

This is the design of the idea `PLAN.md` §3 records. This consumer is the
concrete case.

**Today.** Panic messages are the literal `{Type}: {subject} {verdict}`, for
example `Percent: value not in 0..=100`. The generated error's `Display` puts
the rejected value in the middle (`Percent: value 150 not in 0..=100`, built by
`zz_lib::Messages::around_value`), and the literal macro's error quotes it in
backticks (``Percent: `150` not in 0..=100``). A text set's verdict quotes its
members as written (`not in {"tcp", "udp"}`, a raw string stays raw). Serde
rejects an invalid value with `serde::de::Error::custom` and the panic literal,
without the value. No generated item exposes the domain as data.

**Consequences.**

1. User-facing messages (CLI, config files) must say
   `retry limit not in 1..=10: 50`, not `RetryLimit: value not in 1..=10`. To do
   that, consumers restate each type's range in a `macro_rules!`. They then add
   `const _: () = assert!(T::try_make(MIN).is_ok() && T::try_make(MAX + 1)...)`
   to keep the copy in sync with the declared domain.
2. Text wrappers with a `valid` callback cannot tell *why* a value was rejected
   (see G4). Consumers therefore hand-write `Serialize` and `Deserialize` only
   to improve the error message.
3. A message cannot be matched by prefix or embedded in a quoted log or JSON
   field without escaping: the value sits mid-sentence, and the wording may
   contain quotes and backticks.

**Message format (a rule for every message typekin generates).** Messages are
not freely formatted. Each one is a static part, optionally followed by context
appended at the end:

```text
{static}
{static}: {context}
```

- The static part comes first, always. It is a literal fixed at expansion per
  type and failure kind: exactly today's panic literal
  (`{Type}: {subject} {verdict}`, or its noun form below), and exactly what the
  error's `message()` returns.
- Context is append-only: a colon, a space, and then the context, at the end.
  Nothing is inserted before or inside the static part, so `Display` always
  starts with `message()`, and a consumer can match a failure with
  `starts_with`.
- Context is data, not wording: the rejected value (its `Display`), and in G4
  the callback's reason. Where more than one segment is appended, each segment
  gets its own colon and space, in an order fixed per failure kind and recorded
  in the ADR.
- Good: `RetryLimit: value not in 1..=10: 50`. Bad:
  `RetryLimit: value 50 not in 1..=10`,
  `value 50 is out of accepted range 1..=10`.
- The wording typekin writes never contains a quote (`'`, `"`) or a backtick.
  This covers the static part, the verdict, the noun, the separators, and
  anything else typekin spells. Appended context is the consumer's data, written
  verbatim without quoting or escaping; it is always last, so it needs no
  delimiter.
- One exception: a text set's verdict quotes its members, because an unquoted
  list is ambiguous (an empty member, or one containing a comma, `{` or `}`).
  Each member is written in `str`'s `Debug` form: `"` delimiters, with `"`, `\`
  and control characters escaped, so a raw string literal is written escaped,
  not as declared: `Proto: value not in {"tcp", "udp"}`.
- Scope: typekin's own code. That is panics and const-evaluation panics of
  generated code (the literal macro's error included), the generated errors'
  `message()` and `Display`, `{Type}ParseError`, and the message typekin passes
  to `serde::de::Error::custom`. Expansion-time macro diagnostics are not
  covered. Serde's own errors (``invalid type: string "x", expected u8``, from
  the primitive's `Deserialize`) and what a format adds around typekin's message
  (`at line 1 column 9`) are serde's and may contain backticks and quotes;
  typekin writes no code to rewrite or avoid them. The rule binds every later
  item too (G4, P1–P6).
- Consequences for today's output:
  - the error `Display` moves the value to the end
    (`Percent: value not in 0..=100: 150`); `around_value` goes away;
  - the literal macro drops the backticks and appends the literal's tokens:
    `Percent: literal not in 0..=100: 150` (still a `concat!` of literals);
  - a text set's verdict writes each member in `Debug` form instead of its
    tokens as declared;
  - typekin's Serde rejection appends the value like the error's `Display`.

**Needed.**

- An optional per-wrapper `noun = "retry limit"` (or `message = "..."`, which
  replaces the whole static part). In the ingress message it replaces
  `{Type}: value` (`retry limit not in 1..=10`); elsewhere it replaces `{Type}`
  (`retry limit: operation result not in 1..=10`). It applies to panic messages,
  the generated error's `message()` and `Display`, and Serde errors. The string
  is static: no placeholders, and a `'`, `"`, or backtick in it is an expansion
  error at the key.

- Amend ADR 0035's "never formatted, never carries the value": panic literals
  stay as they are (static part only, never formatted, no value). The generated
  *error type's* `Display` and typekin's Serde rejection append the rejected
  value as context, following the format above. Record why the panic does not.

- typekin's Serde rejection uses the same wording, noun included.

- Publish the domain as items the consumer can use:
  - `const MIN: Self` and `const MAX: Self` (the smallest and largest valid
    values) on integral and float wrappers with a domain;
  - `const DOMAIN: &'static str`, the domain as written. It obeys the same
    no-quote rule (the integral and float domain grammar has no quotes).

  With these, a consumer can build its own messages without restating the range,
  and the const assertions go away.

**Acceptance.**

- e2e tests show the custom wording in `try_make`'s error `Display`, in the
  panic of `of`/`make`, and in a `serde_json` deserialization error.
- e2e tests show that the error's `Display` is its `message()` followed by a
  colon, a space, and the value, for an integral and a float wrapper (text's
  error stays zero-sized and carries no value until G4).
- e2e tests show that no generated message contains `'`, `"`, or a backtick
  outside a text set's members: the literal macro's error, typekin's Serde
  rejection, and a `{Type}ParseError`, each its own test.
- An e2e test shows a text set's verdict with a member that holds a quote, a
  comma, and a brace, written escaped in `Debug` form.
- A unit test shows that a `noun` (or `message`) containing a quote or a
  backtick is rejected at the key.
- `MIN`, `MAX` and `DOMAIN` are tested for a single interval, a union, and a
  domain with holes. `MIN` and `MAX` are the smallest and largest valid values,
  which are always members of a resolved domain. Like `FIRST`, they cannot be
  found at expansion when `valid` callbacks are present: omit them there and
  require `without = ...` as `FIRST` does.

### G4. Text `valid` callbacks that explain the rejection

**Today.** Text `valid` callbacks are `fn(&str) -> bool`. `try_from_str` returns
`Result<Self, ()>`, or the generated error, which carries no reason.

**Consequence.** For "contains `§`, which is not allowed: use letters, digits
and …", consumers keep a second function that finds the offending character.
They call it again in a `map_err` and in hand-written Serde impls.

**Needed.** Also accept `valid = check` where `fn check(&str) -> Result<(), R>`
and `R: Display`. The generated error (with `error = Name`) carries `R`. Its
`Display` appends the reason as G3's context, after the static part:
`Username: value rejected by check: contains §, which is not allowed`. The
reason is the consumer's text, so G3's no-quote rule does not apply to it.
typekin's Serde rejection appends the same reason. Panics keep the static part
only (G3): `Username: value rejected by check`. Integral `valid` callbacks could
take the same form, but text is the priority.

**Acceptance.** e2e tests: a `Result`-returning callback's reason is appended to
the `try_make` error's `Display` and to the Serde error; the `of` panic message
is the static part without the reason. `bool` callbacks keep working unchanged.

---

## 2. Missing profiles

### P1. Text profiles: declarative constraints

**Today.** Text accepts either a literal `domain = {"a", "b"}` or opaque `valid`
callbacks. Real-world text types mostly differ by length and allowed characters.
Each one gets a hand-written callback:

| Shape seen in practice | Hand-written rule today |
| --- | --- |
| Display name | 3..=30 bytes, ASCII alphanumeric or ` `, `-`, `_` |
| Protocol token | non-empty, ASCII alphanumeric or ``!#$%&'*+-.^_`|~`` |
| Lower-case token | same as the protocol token, plus no ASCII upper-case |
| Identifier from an external tool | 1..=128 printable ASCII, without `/` or `"` |
| Free text from a device | at most 4096 bytes, no NUL |
| Header-like value | no control characters except tab |
| OS path or port name | non-empty, no NUL |

Because a callback is opaque, typekin cannot:

- name the offending character or the length in the error (compare G4);
- prove that one text type fits inside another for `typekin` text friends.
  Implication works only for literal domains, and a target with `valid`
  callbacks is never implied.

**Needed.** Declarative text constraints, usable together with each other and
with `valid`:

```rust
#[typekin::text(len = 3..=30, chars = [ascii_alphanumeric, ' ', '-', '_'])]
pub struct DisplayName(String);

#[typekin::text(len = 1.., chars = [ascii_graphic], forbid = ['/', '"'])]
pub struct ToolId(String);

#[typekin::text(len = ..=4096, forbid = ['\0'])]
pub struct DeviceText(String);

#[typekin::text(forbid = [ascii_control], allow = ['\t'])]
pub struct FieldValue(String);
```

- `len`: a byte-length range, using the integral range syntax.
- `chars`: allowed characters, given as `char` literals and named classes. The
  class names are the `char::is_ascii_*` method names, plus `ascii`.
- `forbid`: characters or classes that are never allowed. `allow` lists
  exceptions that win over `forbid`.
- Optional `case = lower | upper` (no characters of the other case).
- Validation is one pass over the bytes. It is ASCII-fast where every class
  involved is ASCII.
- The generated error says which constraint failed, in G3's format. The static
  part names the constraint by its key and never lists its characters (they
  would need quotes): `DisplayName: length not in 3..=30`,
  `DisplayName: character not allowed by chars`,
  `ToolId: character not allowed by forbid`. The context is the length found or
  the first rejected character: `DisplayName: length not in 3..=30: 42`,
  `ToolId: character not allowed by forbid: /`. The byte offset is a field of
  the error, not part of the message. Serde uses the same text.
- Text implication for `typekin` text friends: a source whose length range and
  character set are subsets of the target's implies the target. That applies
  when the target has no `valid` callback; otherwise only the declarative part
  is implied.
- Mutating methods (`try_insert`, `map`, …) revalidate as today.
- Possibly provide named presets on top: `token` (the RFC 9110 token), `label`
  (DNS label rules), `printable`. Decide in the ADR which presets, if any, are
  worth having.

**Acceptance.**

- e2e tests for each constraint, the combined error messages, and Serde.
- A `typekin` text friend between two declarative types skips validation (an
  absence test). It still validates when the target is wider in length but
  narrower in characters.
- An example with its expansion.

### P2. Parsed text: `parsed = T`

**Today.** A frequent text type means "a string that parses as `T`", such as a
socket address, a URL or a host. The validator is `|s| s.parse::<T>().is_ok()`.
The consumer then writes
`fn value(&self) -> T { self.parse().unwrap_or_else(|_| unreachable!()) }`,
parsing a second time behind an `unreachable!`.

**Needed.**

```rust
#[typekin::text(parsed = std::net::SocketAddr, valid = nonzero_port)]
pub struct BindAddress(String);

let address: SocketAddr = bind.parsed();   // infallible
```

- `parsed = T` with `T: FromStr`. Validation is `T::from_str(s).is_ok()`, and it
  combines with `valid` and the P1 constraints. The `valid` callbacks may take
  `&T` instead of `&str`: decide in the ADR.
- `parsed(&self) -> T` is infallible. Choose between re-parsing (no layout
  change, `T` needs no `Clone`) and storing `T` beside the `String` (layout
  change, so it is not `repr(transparent)`). Re-parsing is the safe default. An
  opt-in `with = store_parsed` is an option.
- The `FromStr` error's `Display` is appended as G3's context:
  `BindAddress: text not a SocketAddr: invalid socket address syntax`. Panics
  keep the static part only (compare G4).

**Acceptance.**

- e2e tests: `parsed()` round trip, the `try_make` error's `Display` and the
  Serde error ending in `T::Err`'s text, and the `of` panic without it.
- A type whose `FromStr` is not deterministic is the consumer's problem.
  Document that.

### P3. `duration`: a bounded `Duration` counted in whole units

**Today.** Typekin wraps primitives, `String` (`text`) and bit-packed structs
(`packed`), not `Duration`. Configuration and protocol fields holding a
`Duration` "as whole milliseconds in 1..=300_000" or "as whole seconds in
1..=86_400" need a hand-written const-generic Serde helper:
`Whole<UNIT, MIN, MAX>` with `from_count`, `count`, `parse`, `serialize`,
`deserialize`, and `_option` variants. Every field uses it through
`#[serde(with = "...")]`.

**Needed.**

```rust
#[typekin::duration(
    unit = millis,
    domain = 1..=300_000,
    with = [serde, from_str, display],
)]
pub struct Timeout(core::time::Duration);

let t = Timeout::try_from_count(500)?;          // 500 ms
let d: Duration = t.into();                     // also t.get()
assert_eq!(t.count(), 500);
Timeout::try_make(Duration::from_micros(1500)); // Err: not whole millis
```

- `unit = nanos | micros | millis | secs | mins | hours`. `domain` is written in
  counts of that unit, using the integral domain language (ranges, holes,
  unions).
- Construction: `try_from_count(u64)`, `try_make(Duration)` (rejects durations
  that are not whole multiples of the unit, never rounds), `of` for friends, and
  literal macros as for integral.
- Access: `count() -> u64`, `get() -> Duration`, and `From<Self> for Duration`.
- Ordering, `Eq` and `Hash`. Comparison with `Duration` as an opt-in `Rel`.
- Arithmetic: off by default. If enabled, follow the `sequential` profile
  (checked, then validated), with `checked_*` forms (ADR 0037).
- Serde writes the integer count and reads an integer count. Rejections follow
  G3, with the unit in the static part and the value appended:
  `Timeout: millis not in 1..=300000: 500000`, and
  `Timeout: duration not a whole number of millis: 1.5ms` (the context is the
  `Duration`'s `Debug` form, since it has no `Display`). The G3 noun replaces
  `Timeout` as for integral.
- `from_str` parses a plain decimal count. Whether to also accept a suffix
  (`500ms`) is for the ADR.
- Also emit a Serde "with" module, `Timeout::serde`, so a plain `Duration` field
  (and `Option<Duration>`) can use the same format without changing the field's
  type. Consumers migrate in steps.
- `const` support as for integral (`konst`).

**Acceptance.**

- e2e tests: unit conversion at both ends of `u64` (no overflow in
  `count * unit`), rejecting non-whole durations, Serde round trip and errors,
  the `Option` Serde module, `no_std`.
- An example with its expansion.

### P4. `bytes`: fixed-width byte identifiers

**Today.** Hardware and protocol identifiers are often `[u8; N]` written as `2N`
hex digits (serial numbers, UIDs, MAC-like values). Integral wrappers cannot
hold arrays, and `fmt_hex_lower` forwards to the primitive's `LowerHex`, so it
is not fixed-width. Consumers hand-write `from_bytes`, `bytes`, a zero-padded
hex `Display`, a `FromStr` (exact length; upper- or lower-case digits) and Serde
through the string.

**Needed.**

```rust
#[typekin::bytes(len = 12, fmt = hex_lower, with = [serde, from_str, display])]
pub struct DeviceUid([u8; 12]);

let uid = DeviceUid::from_bytes(raw);   // const
assert_eq!(uid.to_string().len(), 24);
let back: DeviceUid = "00A1…".parse()?; // accepts either case
```

- The field is `[u8; N]`.
- `fmt = hex_lower | hex_upper` is the first version. Base32/64 later, if ever.
- `from_bytes` and `bytes` are `const`. `Copy`, `Eq`, `Ord`, `Hash` and `Debug`
  (the hex form).
- `FromStr` and Serde reject a wrong length or a non-hex digit, following G3:
  `DeviceUid: text not 24 hex digits: 23` (the length found appended) and
  `DeviceUid: character not a hex digit: g` (the first offending character
  appended).
- Optional `valid` callback on `&[u8; N]` (for example, "not all zero"),
  validated on every ingress.
- No allocation in `Display` or `FromStr`.

**Acceptance.** e2e tests: round trip, both cases accepted, length and digit
errors, Serde, `no_std`, the `valid` callback.

### P5. Rescaling between bounded types, and clamping constructors

**Today.** Bounded integers often express the same quantity on different scales:
0..=255 (a colour channel), 0..=100 (a percentage), a float fraction. Consumers
write the conversions by hand: `((v * 100 + 127) / 255) as u8` followed by
`try_make(..).expect("cannot fail")`, and
`try_make(x.clamp(0.0, 100.0) as u8).ok()`. The arithmetic is easy to get wrong
(intermediate overflow, rounding direction), and the `expect` is never proven.

**Needed.**

1. A rescale friend capability, proven at expansion like `Within`:

   ```rust
   #[typekin::int(domain = 0..=100, friend = _(Channel) -> Rescale)]
   pub struct Percent(u8);
   // Percent::rescale(channel): maps Channel's hull linearly onto Percent's hull,
   // rounding half away from zero, computed in a wide enough intermediate type.
   ```

   - It needs a single-interval domain on both sides; anything else is an error.
   - The rounding mode is configurable (`round = half_away | floor | ceil`),
     with `half_away` as the default.
   - The result needs no validation by construction (document it as "Cannot fail
     validation").
   - If G2 (deferred, `NOT_NOW.md`) lands, the declaration can also sit on the
     source side across crates.

2. Clamping constructors on integral and float wrappers whose domain is a single
   interval:
   - `make_clamped(raw) -> Self`;
   - `from_f64_clamped(f64) -> Option<Self>` for integers. It rounds half away
     from zero and returns `None` only for NaN.

   Neither is generated for domains with holes, because clamping into a hole has
   no single answer.

**Acceptance.**

- An exhaustive test for 8-bit-to-8-bit rescaling under every rounding mode,
  checked against a reference written with `f64`/`i128`.
- A `u64`-to-`u8` rescale: no intermediate overflow.
- Clamping at both ends; NaN, ±∞.

### P6. `version`: a format or protocol version

**Today.** File formats and RPC protocols carry a version number. Consumers use
`nominal` without a `domain` on purpose, so that deserializing an unknown
version succeeds: a validated type fails inside the deserializer
(`FormatVersion: value not in 1..=2`, without the version found), before the
code can report its own "unsupported version N; this build reads 1..=2" or fall
back. Each one adds a `CURRENT` constant and a hand-written support check.

**Needed.**

```rust
#[typekin::version(supported = 1..=2, current = 2, with = [serde, display])]
pub struct FormatVersion(u16);

FormatVersion::CURRENT;                 // 2
let v: FormatVersion = /* deserialized: any u16 */;
// Err: FormatVersion: version not in 1..=2: 7
v.require_supported()?;
v.is_supported();
```

- Every raw value is constructible and deserializable. `supported` is a separate
  domain (the integral domain language), not a validation domain.
- `current` must lie in `supported`, checked at expansion.
- `CURRENT`, `is_supported()`, and `require_supported() -> Result<Self, E>`,
  where `E` is generated and carries the found value. Its `Display` follows G3:
  the static part names the supported set, the found value is appended
  (`FormatVersion: version not in 1..=2: 7`). Make `E` configurable with
  `error = Name`.
- `nominal` semantics, plus `Ord` (versions compare). No arithmetic.

**Acceptance.** e2e tests: an unsupported value deserializes and is then
rejected by `require_supported` with the expected message; `current` outside
`supported` fails expansion; Serde round trip.

---

## 3. Out of scope

- Runtime-dependent bounds, such as a value whose maximum depends on another
  field selected at run time. Leave them to the consumer.
- Anything about the consumer's own types beyond the shapes described here.
