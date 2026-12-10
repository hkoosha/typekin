# ADR 0035: Duration

- Status: Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-10)
- Related: `typekin-macros/src/duration.rs` (`Cfg`, `Unit`, `DurationFlag`, `DurationName`, `DurationMaker`,
  `make_from_count_clamped`, `make_serde_module`), `typekin-macros/src/zmachinery/zz_methods_duration.rs` (`MathOp`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`Key::Unit`, `Site::Duration`, `Messages::valuing`, `Messages::lead`,
  `check_attributes`, `repr_transparent`), `typekin-macros/src/zmachinery/zz_lit.rs` (`LitMacro::constructing_with`),
  `typekin-macros/examples/my_duration.rs`, `typekin-macros/src/ztests/e2e/test_duration.rs`,
  `typekin-macros/src/ztests/unit/t_duration.rs`; ADR 0002, ADR 0007, ADR 0008, ADR 0010, ADR 0013, ADR 0014, ADR 0018,
  ADR 0020, ADR 0021, ADR 0022, ADR 0023, ADR 0024, ADR 0027, ADR 0034, ADR 0037, ADR 0038

## Context

Configuration and protocol fields hold a `Duration` "as whole milliseconds in 1..=300_000" or "as whole seconds in
1..=86_400". Consumers hand-wrote a const-generic helper (`Whole<UNIT, MIN, MAX>`) with `from_count`, `count`, `parse`,
and Serde `with` functions, and used it through `#[serde(with = "...")]` on every field. Typekin wrapped primitives,
text, and bit-packed records, but not `Duration`.

## Decision

``` rust
#[typekin::duration(
    unit = millis,
    domain = 1..=300_000,
    with = [serde, from_str, display, math_add],
    friend = _(Duration) -> [Make, Rel],
)]
pub struct Timeout(Duration);

let timeout = Timeout::try_from_count(500).unwrap();
assert_eq!(Timeout::of(Duration::from_secs(1)).count(), 1000);
assert!(timeout > Duration::from_millis(499));
const QUICK: Timeout = timeout!(250);
```

### The item and its storage

- `#[typekin::duration(unit = ..., ...)]` takes a non-generic tuple struct with exactly one **private** field of type
  `Duration`, written `Duration`, `core::time::Duration`, or `std::time::Duration` (leading `::` allowed on the two
  paths). Generated code always names `::core::time::Duration`; a bare `Duration` that resolves to another type is
  rustc's type error. A visible field is an error: unlike integral, which documents a visible field as the caller's
  risk, a duration has nothing to gain from one, and it would bypass the fraction check as well as the domain.
- The struct keeps its `Duration` field, is `#[repr(transparent)]` (an item's own `#[repr]` is an error, ADR 0022), and
  derives `Clone`, `Copy`, `Debug` (`Timeout(500ms)`), `PartialEq`, `Eq`, `PartialOrd`, `Ord`, and `Hash` (all by
  `::core` path). Equal durations have equal counts, so the derives order and hash by count; the derived `PartialEq` is
  structural, so constants match as patterns. The derives are unconditional: a duration has no reason to drop one, and
  the item may derive nothing itself, `Default` included (it would build a zero `Duration` without validation);
  `duration` generates no `Default`.
- `raw()` returns the field (free; ADR 0018), and so does `From<Self> for Duration`. `count()` computes the count from
  `as_secs`/`subsec_nanos` with wrapping arithmetic: every stored duration is a whole number of units whose count fits a
  `u64`, so the arithmetic never wraps, and `count()` has no overflow check to panic on (and needs no
  `#[track_caller]`).
- The item and its generated code are hidden in a private module, as in every family (ADR 0013).

### `unit` and `domain`

- `unit = nanos | micros | millis | secs | mins | hours` is required (`Unit`, a `Named` table; `Key::Unit`). `domain` is
  the integral domain language over the count, resolved for `u64` (ADR 0002): ranges, holes, unions, `mul`, lenses.
  Domains admitting every `u64` or none are errors, as for integral.
- **An omitted domain** means every count a `Duration` can hold: no validation for `nanos` to `secs`, and
  `..=u64::MAX / 60` (`..=307445734561825860`) or `..=u64::MAX / 3600` (`..=5124095576030431`) for `mins` and `hours`.
  That implicit bound is an ordinary resolved domain spanned at `unit`: it appears in messages
  (`Mins: mins not in ..=307445734561825860`) and generates the literal macro. It is not a written domain, so it
  publishes no `MIN`, `MAX`, or `DOMAIN` (ADR 0023).
- **Counts a `Duration` cannot hold.** Below a minute every `u64` count is representable (`u64::MAX` seconds is the
  `Duration` maximum's whole part). For `mins` and `hours` a written domain whose largest member (its `Within` form)
  exceeds the bound is an error at the domain: "the domain admits more hours than a Duration holds, 5124095576030431;
  bound it with `..=5124095576030431`". A domain without a form (`count_ones in {3}`) is an error naming why typekin
  cannot bound it. So validation alone guarantees that `count * unit` fits, and building the `Duration`
  (`from_secs(count.wrapping_mul(60))`) cannot overflow.

### Construction

- `try_from_count(u64)` validates the count and builds the `Duration` with `from_nanos`, `from_micros`, `from_millis`,
  or `from_secs`.
- `try_make(Duration)` never rounds. It checks, in this order: the duration is a whole number of units (`NotWhole`;
  `nanos` cannot fail it), the count fits a `u64` (`TooLong`; only `nanos`, `micros`, and `millis` can fail it:
  `Duration::MAX` holds about 1.8e28 nanoseconds), then the domain (`Invalid`). The count is computed with `checked_mul`
  and `checked_add`, never in `u128`.
- Without `error = Name` both return the rejected input, as integral's `try_make` returns the raw value.
- `of<T: Make>(T)` and `try_of` for friends through the shared protocol (ADR 0024): the seal converts the friend into a
  `Duration`, and `of` panics through the private `_or_panic`, which runs the same checks, with the failing check's
  static message.
- `from_count_clamped` clamps a count into the domain. It exists wherever the domain is one interval, with no flag of
  its own, as integral's clamping constructors do (ADR 0027).
- The literal macro checks the count with `try_from_count` (`timeout!(500)`, `timeout!(const 500)`; ADR 0034).

### Friends

- `friend = _(Type) -> Make`, `-> Rel`, or both. An implicit `_` converts with `Into<Duration>`; `conversion(Type)` with
  the function. `Duration` itself and other duration types (which implement `From<Self> for Duration`) are the natural
  friends.
- `Rel` compares the durations, one impl pair per `Rel` friend (ADR 0020). A `Duration` friend also gets
  `PartialEq<Self>` and `PartialOrd<Self>` for `Duration`, as integral's primitive does on the left.
- A friend without capabilities, `Math`/`Bit`/`Within`/`Rescale` ("unknown duration capability"), the `typekin` marker
  and `via` (both are integral or text domain proofs), and the type itself (`Self` or its name) are errors: it always
  compares with itself, and `of` would rebuild a valid value. There is no default capability: integral's default,
  `Math`, has no meaning here.

### Arithmetic

- Off by default; opt in per operation with typed flags (`DurationFlag`): `math_add`, `math_sub` (another duration of
  the type), `math_mul`, `math_div` (a `u64` factor). Integral chooses its operators by profile (ADR 0014); a duration
  has no profiles, so these flags are its only operator switches. Each flag generates the operator, its assignment
  (`AddAssign`, …), and its `checked_*` form (ADR 0021).
- The operators follow `sequential`: the count operation is checked (`u64::checked_*`), then validated. They panic with
  the type's messages: `Elapsed: arithmetic overflow` (overflow and subtraction below zero),
  `Elapsed: operation has no result (overflow or division by zero)` (division by zero), and a rejected result with the
  ingress message, as integral's operators do (`Timeout: millis not in 1..=300000`). The checked forms return `None` in
  each of those cases and never panic. Integer division truncates the count; it is the count that is divided.
- A duration takes no `profile`, so it has no `checked` form (ADR 0008), and it has no `unsafe`.

### Messages and `error = Name`

- Messages follow ADR 0007's format, built at expansion:
  - `Timeout: millis not in 1..=300000` (the unit replaces `value`; `Messages::valuing`), context the count;
  - `Timeout: duration not a whole number of millis`, context the `Duration`'s `Debug` (`1.5ms`), since it has no
    `Display`;
  - `Timeout: duration longer than u64::MAX millis`, context the `Debug` form.
- `noun` replaces `{Type}: millis` in the ingress message and `{Type}` in the others
  (`expiry: duration not a whole number of secs: 1.5s`); `message` replaces all three, since each rejects an ingress
  (`a pause must be 1 to 60 seconds: 1.5s`). The domain is written as given: `domain = 1..=300_000` says `1..=300_000`,
  as integral's messages and `DOMAIN` do.
- `error = Name` generates `Name`, an enum with `NotWhole(Duration)` where a duration can be fractional (every unit but
  `nanos`), `TooLong(Duration)` where it can hold more units than a `u64` counts (`nanos`, `micros`, `millis`), and
  `Invalid(u64)` where the count is validated: variants follow the configuration, not reachability. `try_make` returns
  it.
- `try_from_count` returns a second generated error, `{Type}CountError`: `Invalid(u64)` where the count is validated,
  else no variant (uninhabited, zero-sized; `try_from_count` cannot fail then). One error for both constructors cannot
  keep both `Result` sizes (Evidence), so "no `Result` may grow" holds for both: `Result<T, Name>` equals
  `Result<T, Duration>` and `Result<T, {Type}CountError>` equals `Result<T, u64>` for every variant configuration.
- Each error has `message()` (const like `try_make`), `Display` (the message, then `:` and the count or the `Debug`
  form), and `core::error::Error`. `FromStr` returns the zero-sized `{Type}ParseError`:
  `Timeout: text not a u64 or millis not in 1..=300000`. `error = Name` is never needless: `try_make` can always reject
  something. Errors are declared beside the item and re-exported from the hidden module.

### Text and Serde

- `with = from_str` reads the count as `u64::from_str` does (a leading `+` included) and validates it, with no unit
  suffix: a suffix would duplicate `unit`, and `500s` on a `millis` type would have to be rejected or converted, both
  surprising. `with = display` writes the count, so `to_string().parse()` round trips. Both are off by default.
- `with = serde` (off by default): `Serialize` writes the count as a `u64`; `Deserialize` reads a `u64` and validates
  it, rejecting with the ingress message and the count (`Timeout: millis not in 1..=300000: 500000`) (ADR 0037).
- **The Serde `with` module.** Rust has no modules inside types, so the module is declared beside the type:
  `{type}_serde` (`timeout_serde`, `DurationName::SerdeModule`) with `serialize`/`deserialize` for a plain `Duration`
  field, and `{type}_serde::option` for an `Option<Duration>`. It is declared outside the lint scope with the item's
  visibility and re-exported from the hidden module, as the error types are. It writes and reads the type's format.
  Serializing a plain `Duration` validates it as `try_make` does and fails with that message and context
  (`Timeout: duration not a whole number of millis: 1.5ms`): what it writes always reads back. The module names the type
  through `super::`, so it does not work for a type declared inside a function body (where `super::` leaves the
  function), which is rustc's error, as it is for the hidden module itself (ADR 0013).

### Constness

- `konst = none | read | stable | nightly`, default `stable` (ADR 0010). A duration has no callbacks, so `read` equals
  `stable`. Under `stable`: `count`, `raw`, `try_from_count`, `try_make`, `from_count_clamped`, the `checked_*` forms,
  and the errors' `message()` are `const fn`, and the literal macro is generated. `nightly` adds `const impl` for the
  operators and their assignments, `From<Self> for Duration`, and the friend protocol with `of` and `try_of`
  (`const trait`; a `Make` friend's conversion must then be const, as `Duration`'s own is). Comparisons, `Rel` included,
  stay non-const: core's `Duration` comparisons are not `const`, and the derives are structural.

### Runtime, constants, and unsupported keys

- `MIN`, `MAX`, and `DOMAIN` publish a written domain (ADR 0023). Under `with = rt` a duration implements `UnitDuration`
  and `Bounded`; its constructors and accessors stay inherent (ADR 0038).
- `Site::Duration` names every key `duration` does not take: "`duration` does not support `valid`". Unknown names stay
  "unknown attribute", unknown flags "unknown flag". Not supported, by design: `valid` callbacks (the count's validation
  is the domain; a callback would block the `mins`/`hours` bound proof), `refine`, `unsafe_code`, `profile`, `tree`,
  `std`, `repr = T`, and integral's other keys.
- Not generated: `Within` source constants (a duration is no integral source) and `TryFrom<Duration>` (`try_make` is the
  fallible constructor).

## Evidence

`Result` sizes on x86-64 with `T` a transparent `Duration` wrapper, pinned in `test_duration.rs`:

- `Result<T, u64>` is 16 bytes: the `u64` fits beside the `Duration`'s nanos niche. `Result<T, Duration>` is 24.
- Any error carrying a `Duration`, or more than one variant beside a `u64` (`{Invalid(u64), Rejected(Duration)}`,
  `{Invalid(u64), NotWhole, TooLong}`), makes `Result<T, Name>` 24, since Ok and Err then both overlap the nanos field.
  Only an error of at most 8 bytes keeps 16, and that cannot carry the rejected `Duration` for its context.

## Rejected alternatives

- **Storing the count instead of the `Duration`.** It would make `count()` free and `raw()` a multiplication, and change
  the declared field; the item keeps what it declares, and reading the `Duration` is the more common call.
- **Folding the `mins`/`hours` bound into validation silently.** It would reject a count with a message naming a domain
  that admits it (`Hours: hours not in 1..: 9999999999999999`).
- **`try_from_count` keeping `Result<Self, u64>` under `error = Name`.** The count rejection would have no `message()`,
  `Display`, or `Error`.
- **One error for both constructors.** It grows `Result<T, u64>` from 16 to 24 bytes (Evidence).
- **Separate `assign_*` flags.** A duration operator without its assignment has no use.
- **A `repr` flag** (`without = repr`, letting the item write its own `#[repr]`). The transparent layout is part of what
  the wrapper promises, and a switch for one generated item is the surface ADR 0022 rejects.
- **A flag for `from_count_clamped`** (`fn_from_count_clamped`). Where the domain is one interval the function cannot
  fail; a switch for it is a single-item switch (ADR 0022).
- **`Rem` and `u64 * T`.** Not provided; no reason was recorded.
- **A generic `Whole<UNIT, MIN, MAX>` helper with one Serde module.** Typekin generates per type.
- **A Serde module that writes plain durations unchecked.** It would write counts that cannot be read back, or truncate.
- **A unit suffix in `FromStr` and `Display` (`500ms`).** It duplicates `unit`, and a different suffix would have to be
  rejected or converted.

## Consequences

- `typekin::duration` is an entry point with the example `my_duration`.
- `Key::Unit` is a key every other family reports as unknown (or, for `packed` and `bytes`, "does not support").
