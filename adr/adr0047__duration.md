# ADR 0047: `duration`: a `Duration` counted in whole units

- Status: Implemented; `without = repr` superseded by ADR 0067
- Date: 2026-11-29
- Related: `src/duration.rs` (`Cfg`, `Unit`, `DurationFlag`, `DurationName`, `DurationMaker`), `src/zz_lib.rs`
  (`Key::Unit`, `Site::Duration`, `Messages::valuing`, `Messages::lead`), `src/zz_lit.rs`
  (`LitMacro::constructing_with`), `src/lib.rs` (`duration`), PLAN.md §2 P3; ADR 0005, ADR 0006, ADR 0008, ADR 0015, ADR
  0025, ADR 0033, ADR 0035, ADR 0037, ADR 0043

## Context

Configuration and protocol fields hold a `Duration` "as whole milliseconds in 1..=300_000" or "as whole seconds in
1..=86_400". Consumers hand-write a const-generic helper (`Whole<UNIT, MIN, MAX>`) with `from_count`, `count`, `parse`,
and Serde `with` functions, and use it through `#[serde(with = "...")]` on every field. Typekin wrapped primitives,
`String`, and bit-packed records, but not `Duration`.

## Decision

### The item and its storage

- `#[typekin::duration(unit = ..., ...)]` takes a non-generic tuple struct with exactly one **private** field of type
  `Duration`, written `Duration`, `core::time::Duration`, or `std::time::Duration` (leading `::` allowed on the two
  paths). Generated code always names `::core::time::Duration`; a bare `Duration` that resolves to another type is
  rustc's type error. A visible field is an error: unlike integral, which documents a visible field as the caller's
  risk, a duration has nothing to gain from one, and it would bypass the fraction check as well as the domain.
- The struct keeps its `Duration` field, `#[repr(transparent)]` unless `without = repr`, and derives `Clone`, `Copy`,
  `Debug` (`Timeout(500ms)`), `PartialEq`, `Eq`, `PartialOrd`, `Ord`, and `Hash` (all by `::core` path). Equal durations
  have equal counts, so the derives order and hash by count; the derived `PartialEq` is structural, so constants match
  as patterns. The derives are unconditional: these are the traits PLAN asked for, and a duration has no reason to drop
  one.
- `get()` returns the field (free), and so does `From<Self> for Duration`. `count()` computes the count from
  `as_secs`/`subsec_nanos` with wrapping arithmetic: every stored duration is a whole number of units whose count fits a
  `u64`, so the arithmetic never wraps, and `count()` has no overflow check to panic on (and needs no
  `#[track_caller]`).
- Storing the count instead would make `count()` free and `get()` a multiplication, and change the declared field.
  Rejected: the item keeps what it declares, and `get()` is the more common call.
- `hide_in` is on by default, as for integral, text, and the bitflag root. `#[derive(Default)]` below the attribute is
  an error (it would build a zero `Duration` without validation); `duration` generates no `Default`.

### `unit` and `domain`

- `unit = nanos | micros | millis | secs | mins | hours` (required; `Unit`, a `Named` table; a new `Key::Unit` row).
  `domain` is the integral domain language, resolved for `u64` through `ValidationCfg` (`domain::syntax`,
  `domain::int`): ranges, holes, unions, `mul`, lenses. Domains admitting every `u64` or none are errors, as for
  integral.
- **An omitted domain** means every count a `Duration` can hold: no validation for `nanos` to `secs`, and
  `..=u64::MAX / 60` (`..=307445734561825860`) or `..=u64::MAX / 3600` (`..=5124095576030431`) for `mins` and `hours`.
  That implicit domain is an ordinary resolved domain spanned at `unit`: it appears in messages
  (`Mins: mins not in ..=307445734561825860`) and generates the literal macro.
- **Counts a `Duration` cannot hold.** Below a minute every `u64` count is representable (`u64::MAX` seconds is the
  `Duration` maximum's whole part). For `mins` and `hours` a written domain whose largest member (its `Within` form,
  `ValidationCfg::highest`) exceeds the bound is an error at the domain: "the domain admits more hours than a Duration
  holds, 5124095576030431; bound it with `..=5124095576030431`". A domain without a form (`count_ones in {3}`) is an
  error naming why typekin cannot bound it. So validation alone guarantees that `count * unit` fits, and building the
  `Duration` (`from_secs(count.wrapping_mul(60))`) cannot overflow. Rejected: folding the bound into validation
  silently, which would reject a count with a message naming a domain that admits it
  (`Hours: hours not in 1..: 9999999999999999`).
- The unit is the subject of the ingress message (below), not `value`.

### Construction

- `try_from_count(u64) -> Result<Self, u64>` validates the count and builds the `Duration` with `from_nanos`,
  `from_micros`, `from_millis`, `from_secs`.
- `try_make(Duration) -> Result<Self, Duration>` never rounds. It checks, in this order: the duration is a whole number
  of units (`NotWhole`; `nanos` cannot fail it), the count fits a `u64` (`TooLong`; only `nanos`, `micros`, and `millis`
  can fail it: `Duration::MAX` holds about 1.8e28 nanoseconds), then the domain (`Invalid`). The count is computed with
  `checked_mul` and `checked_add`, never in `u128`.
- Without `error = Name` both return the rejected input, as integral's `try_make` returns the raw value.
- `of<T: Make>(T) -> Self` for friends through the shared protocol (`zz_friend::emit_protocol`): the seal converts the
  friend into a `Duration`, `Make::make` calls the private `_or_panic`, which runs the same checks and panics with the
  failing check's static message.
- Literal macro (`zz_lit`, ADR 0002): `timeout!(500)` checks the count with `try_from_count` in a `const` item,
  `timeout!(const 500)` in an inline `const` block. `LitMacro::constructing_with` names the constructor; integral and
  bitflag keep `try_make`. It is generated by default where the count is validated and `konst` is not `none`;
  `with = lit_macro`, `lit_name`, and `lit_path` behave as for integral, including their errors.

### Friends

- `friend = _(Type) -> Make`, `-> Rel`, or both (`FRIENDS`, a `CapabilityPolicy` in `duration.rs`). An implicit `_`
  converts with `Into<Duration>`; `conversion(Type)` with the function. `Duration` itself and other duration types
  (which implement `From<Self> for Duration`) are the natural friends.
- `Rel` generates `PartialEq<T>` and `PartialOrd<T>` for every `Rel` friend `T` (bound by the sealed `Rel` and `Copy`,
  as integral does), comparing the durations. A `Duration` friend also gets `PartialEq<Self>` and `PartialOrd<Self>` for
  `Duration`, as integral's primitive does on the left.
- Rejected: a friend without capabilities, `Math`/`Bit`/`Within` ("unknown duration capability"), the `typekin` marker
  and `via` (both are integral or text domain proofs), and the type itself (`Self` or its name): it always compares with
  itself, and `of` would rebuild a valid value. There is no default capability: integral's default, `Math`, has no
  meaning here.

### Arithmetic

- Off by default; opt in per operation with typed flags (`DurationFlag`, the `zz_flags` machinery): `math_add`,
  `math_sub` (another duration of the type), `math_mul`, `math_div` (a `u64` factor). The names are integral's flags for
  the same operators. Each flag generates the operator, its assignment (`AddAssign`, …), and `checked_add`,
  `checked_sub`, `checked_mul`, `checked_div` (ADR 0037).
- The operators follow `sequential`: the count operation is checked (`u64::checked_*`), then validated. They panic with
  the type's messages: `Elapsed: arithmetic overflow` (overflow and subtraction below zero),
  `Elapsed: operation has no result (overflow or division by zero)` (division by zero), and a rejected result with the
  ingress message, as integral's operators do (`Timeout: millis not in 1..=300000`). The checked forms return `None` in
  each of those cases and never panic. Integer division truncates the count; it is the count that is divided.
- Rejected: separate `assign_*` flags (integral has them on by default; a duration operator without its assignment has
  no use), `Rem`, and `u64 * T`. `panic_at`, `enforcement`, `unsafe_code`, `profile`, and facets are not taken: a
  duration behaves as integral's defaults (`panic_at = anything`, `enforcement = invariant`) and has no `unsafe`.

### Messages and `error = Name` (ADR 0035)

- `{static}` or `{static}: {context}`, built at expansion:
  - `Timeout: millis not in 1..=300000` (the unit replaces `value`; `Messages::valuing`), context the count;
  - `Timeout: duration not a whole number of millis`, context the `Duration`'s `Debug` (`1.5ms`), since it has no
    `Display`;
  - `Timeout: duration longer than u64::MAX millis`, context the `Debug` form.
- `noun` replaces `{Type}: millis` in the ingress message and `{Type}` in the others
  (`expiry: duration not a whole number of secs: 1.5s`); `message` replaces all three, since each rejects an ingress
  (`a pause must be 1 to 60 seconds: 1.5s`), as it replaces each of a text's rejections (ADR 0045). Both are checked at
  the key as for integral. The domain is written as given: `domain = 1..=300_000` says `1..=300_000`, as integral's
  messages and `DOMAIN` do; PLAN's `300000` came from writing it without separators.
- `error = Name` generates `Name`, an enum with `NotWhole(Duration)` where a duration can be fractional (every unit but
  `nanos`), `TooLong(Duration)` where it can hold more units than a `u64` counts (`nanos`, `micros`, `millis`), and
  `Invalid(u64)` where the count is validated: variants follow the configuration, not reachability, as in ADR 0035.
  `try_make` returns it.
- `try_from_count` returns a second generated error, `{Type}CountError` (`DurationName::CountError`): `Invalid(u64)`
  where the count is validated, else no variant (uninhabited, zero-sized; `try_from_count` cannot fail then). One error
  for both constructors cannot keep both `Result` sizes: measured on x86-64 with `T` a transparent `Duration`,
  `Result<T, u64>` is 16 bytes (the `u64` fits beside the `Duration`'s nanos niche) and `Result<T, Duration>` 24; any
  error carrying a `Duration`, or more than one variant beside a `u64` (`{Invalid(u64), Rejected(Duration)}`,
  `{Invalid(u64), NotWhole, TooLong}`), makes `Result<T, Name>` 24, since Ok and Err then both overlap the nanos field.
  Only an error of at most 8 bytes keeps 16, and that cannot carry the rejected `Duration` for its context. So "No
  `Result` may grow" holds for both: `Result<T, Name>` equals `Result<T, Duration>` and `Result<T, {Type}CountError>`
  equals `Result<T, u64>` for every variant configuration (pinned in `test_duration.rs`). Rejected: `try_from_count`
  keeping `Result<Self, u64>` under `error = Name` (no `message()`, `Display`, or `Error` for the count rejection), and
  one error with the growth.
- Each error has `message()` (const like `try_make`), `Display` (the message, then `:` and the count or the `Debug`
  form), and `core::error::Error`. `FromStr` returns the zero-sized `{Type}ParseError`:
  `Timeout: text not a u64 or millis not in 1..=300000`. `error = Name` is never needless: `try_make` can always reject
  something. Errors are declared beside the item and re-exported under `hide_in`.

### Text and Serde

- `with = from_str` reads the count as `u64::from_str` does (a leading `+` included) and validates it; no unit suffix: a
  suffix would duplicate `unit`, and `500s` on a `millis` type would have to be rejected or converted, both surprising.
  `with = display` writes the count, so `to_string().parse()` round trips. Both are off by default.
- `with = serde` (off by default, ADR 0025): `Serialize` writes the count as a `u64`; `Deserialize` reads a `u64` and
  validates it, rejecting with the ingress message and the count (`Timeout: millis not in 1..=300000: 500000`).
- **The Serde `with` module.** PLAN asked for `Timeout::serde`; Rust has no modules inside types, so the module is
  declared beside the type: `{type}_serde` (`timeout_serde`, `DurationName::SerdeModule`) with `serialize`/`deserialize`
  for a plain `Duration`, and `{type}_serde::option` for an `Option<Duration>`. It is declared outside the lint scope
  with the item's visibility and re-exported under `hide_in`, as the error types are, with `#[allow(dead_code)]` since a
  consumer may use the type alone. It writes and reads the type's format. Serializing a plain `Duration` validates it as
  `try_make` does and fails with that message and context (`Timeout: duration not a whole number of millis: 1.5ms`):
  what it writes always reads back. The module names the type through `super::`, so it does not work for a type declared
  inside a function body (where `super::` leaves the function), which is rustc's error, as `hide_in`'s is.
- Rejected: one module per type with a generic `Whole<UNIT, MIN, MAX>` (typekin generates per type), and a module that
  writes plain durations unchecked (it would write counts that cannot be read back, or truncate).

### Constness (ADR 0015)

- `konst = none | stable | nightly`, default `stable`, the master only: `with = konst_*` is "unknown flag"
  (`FlagGrammar::konsts` is `None`). The surface is small, and integral's per-flag names would mostly not apply.
- `stable`: `count`, `raw` (named `get` until ADR 0058), `try_from_count`, `try_make`, the `checked_*` forms, and the
  errors' `message()` are `const fn`, and the literal macro is generated. `nightly` adds `const impl` for the operators
  and their assignments, `From<Self> for Duration`, and the friend protocol with `of` (`const trait`; a `Make` friend's
  conversion must then be const, as `Duration`'s own is). Comparisons, `Rel` included, stay non-const: core's `Duration`
  comparisons are not `const`, and the derives are structural.

### Unsupported keys

- `Site::Duration` names every key `duration` does not take: "`duration` does not support `valid`". Unknown names stay
  "unknown attribute", unknown flags "unknown flag".
- Not supported, by design: `valid` callbacks (the count's validation is the domain; a callback would block the
  `mins`/`hours` bound proof), `refine`, `panic_at`, `enforcement`, `unsafe_code`, `profile`, `facet`, `tree`, `std`,
  `repr = T`, and integral's other keys.
- Not generated: `MIN`, `MAX`, `DOMAIN` (ADR 0043 covers integral and float wrappers), `Within` source constants (a
  duration is no integral source), and `TryFrom<Duration>` (`try_make` is the fallible constructor). None was requested;
  each can be added without changing the above.

## Consequences

- A new entry point, `typekin::duration`, and a new example `my_duration` (expansion stale until regenerated).
- `Messages` gained `valuing` (the ingress subject) and `lead`; existing messages are unchanged, since the default
  subject stays `value`.
- `LitMacro` gained `constructing_with`; integral and bitflag expansions are unchanged.
- `Key::Unit` is a new key: every other family reports it as before (unknown attribute, or `packed`'s "does not
  support").

## Amendment 2026-12-09: concrete comparison impls (ADR 0059)

- `Rel` generates `PartialEq<R>` and `PartialOrd<R>` for each `Rel` friend `R`, bounded on `R: Copy`, instead of one
  impl over every `T: Rel + Copy`.
