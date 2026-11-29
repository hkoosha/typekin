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

### G3 and G4 (implemented 2026-11-29)

G3 (the message format, `noun`/`message`, `MIN`/`MAX`/`DOMAIN`) and G4 (text
`valid = check -> Reason` callbacks) are implemented: ADR 0035 (amendment
2026-11-29) and ADR 0043. ADR 0035's message format (`{static}` or
`{static}: {context}`, no quote or backtick in typekin's words) binds every item
below (P1–P6).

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

## 3. Left from `PLAN_1.md`

`master@0673f12:PLAN_1.md` (error messages, `refine`, niche and pattern-type
storage, friends `via` a typekin type) was implemented on 2026-11-29 and
dropped; these items remain.

### L1. Const-callable `valid` callbacks in `refine`

**Today.** `refine` (ADR 0041) is a domain expression only. Expansion checks
that it lies in `domain` at every pointer width with the shared `Form` subset
check (`zz_domain_within::check_refines`). `valid` callbacks belong to `domain`:
every value must pass them, and they block proofs.

**Needed.** Let a `valid` callback narrow the accepted domain (`refine`) when
rustc can evaluate it. Typekin cannot see a callback's results at expansion, so
the subset check would run as a constant rustc evaluates, as the `Within` table
check already does for const-callable targets (ADR 0024). Decide in an ADR
amendment (ADR 0041) what proves the subset beyond 8-bit tables, and what such a
callback changes for storage, proofs, and the published `Within` constants
(which follow `domain`, ADR 0041).

**Acceptance.** A const callback in `refine` that narrows `domain` compiles; one
that admits a value outside `domain` fails `cargo check` with a counterexample
(a fixture-crate rejection case).

### L2. Regenerate the expansions

`examples/*_exp.rs` were not regenerated (AGENTS.md: only once development is
done). Stale: `my_counter`, `my_error`, `my_flag`, `my_limit`, `my_lit`,
`my_nominal`, `my_packed`, `my_panic_at`, `my_proven`, `my_refine`
(placeholder), `my_sequence`, `my_storage` (placeholder), `my_text`, `my_unit`,
`my_within`. Every item above that adds an example adds to this list.

---

## 4. Out of scope

- Runtime-dependent bounds, such as a value whose maximum depends on another
  field selected at run time. Leave them to the consumer.
- Anything about the consumer's own types beyond the shapes described here.
