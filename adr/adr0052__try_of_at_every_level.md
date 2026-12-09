# ADR 0052: `try_of` and `Make::try_make` at every `panic_at` level

- Status: Accepted; `fn_conv_of` superseded by ADR 0067
- Date: 2026-12-02
- Related: `src/zz_friend.rs` (`Construction`, `Reporting`, `TryMakeWith`, `emit_friend_make`, `emit_friend_try_make`),
  `src/integral/friend.rs` (`protocol_construction`, `friend_constructors`, `try_make_panics`, `try_of_panics`),
  `src/integral/items.rs` (`make_fn_conv_of`, `fn_conv_try_of`, `make_try_make_friend`), `src/integral/within.rs`
  (`typekin_constructor`), `src/integral/cfg.rs` (`IntegralName::TryMakeFriendFn`, `TypekinTryFn`), `src/text/maker.rs`
  (`make_friendship`, `try_make_friend_body`), `src/text/constraints.rs` (`parsed_rejection`), `src/duration.rs`
  (`make_of`, `DurationName::TryOfFn`), `examples/my_within.rs`, `examples/my_text.rs`; amends ADR 0028 and ADR 0040

## Context

At the default `panic_at = anything` a friend converts only through `of`, which panics on a value the target rejects;
`try_of` and the friend `Make::try_make` existed only below `anything`, where they replace `of` (ADR 0028). A downstream
crate (vu1ctl) converts friends whose values it cannot vouch for and wants the rejection as a value without lowering
`panic_at` for the whole type, which would also turn every operator into a `Result`:

```rust
#[typekin::int(domain = 0..=100, friend = typekin _(SampleValue) -> Make)]
struct Percent(u8);

let percent: Result<Percent, u8> = Percent::try_of(sample);
```

## Decision

- **`try_of` exists at every level.** `pub fn try_of<T: Make>(it: T) -> Result<Self, Rejection>` beside `of` at
  `panic_at = anything`, unchanged below it. The rejection is what the type's inherent `try_make` reports: the raw
  value, or the `error = Name` enum (integral, float, bitflag value types); text's `()` or its `Name`; a duration's
  `Duration` or its `Name`. `try_of` is `const` as `of` is (`konst_of`), keeps `#[allow(private_bounds)]`, and is
  `#[track_caller]` only where a friend's `try_make` can panic (`FnAttrs`): at `anything` only in the storage's write
  test, as `try_make`. A function still never changes its signature with the level; `try_of` simply no longer disappears
  at `anything`. `of` keeps its rule (every `Make` friend at `anything`, only `Within` friends below).
- **`Make` has `try_make` beside `make` at `anything`.** The shared protocol emitter owns it: `Construction::reporting`
  is `Reporting::Instead(_or_err)` below `anything` (`try_make` alone, unchanged) or `Reporting::Beside(path)`, a
  constructor from the relation to `Result<Target, Error>`. Each friend says what its `try_make` builds through
  (`TryMakeWith`): the target's constructor, its own (a `typekin` friend's, so implied conjuncts are still skipped), or
  `Ok` of what `make` builds (a `Within` friend, whose `make` cannot fail). `Within` and `Rescale` traits never get
  `try_make`.
- **Integral** (and every fixed-profile entry point, float, bitflag value types) builds `try_make` through two private
  helpers emitted only at `anything`: `_try_make(Raw) -> Result<Self, Rejection>` (`try_make`'s body, only where a
  friend holds `Make`) and, per `typekin` friend, `_typekin_try_{n}`, its constructor reporting instead of panicking.
  Both are `const` by `helper_konst`, as `_or_err` is.
- **Text** has its own `TextMake` trait: it gains `try_make_text(self) -> Result<Self, Error>`, which runs `try_make` on
  the friend's `String` (dropped on a rejection). A `typekin` friend first skips what its source implies, as `make_text`
  does, and still checks `parsed` and the callbacks, reporting them as `try_make` does (each part's variant with a parts
  error).
- **Duration** builds `try_make` through its inherent `try_make` (always generated) and gains `try_of`.
- **Removal follows `of`.** `IntegralFlag::FnConvOf` (`fn_conv_of`) removes `of` and `try_of` together; there is no
  per-function flag for either, so `try_of` is not removable on its own. Text and duration have no flag for `of`, and
  none for `try_of`.
- **Not affected**: the standalone `friends` macro (its `of` calls the user's `of_parts`, which has no rejection), the
  bitflag root protocol (no `Make`), `packed` (no friend constructors), `Rescale` (grants no `Make`), and the runtime
  (`of` and `try_of` stay inherent; no runtime trait mirrors them).

## Consequences

- Every type with a `Make` friend grows `try_of`, and its `Make` trait grows `try_make` at `anything`: the checked-in
  expansions of such examples are stale until regenerated.
- A `Within` friend's `try_make` at `anything` is `Ok(_within(raw))`; below `anything` it still validates through
  `_or_err` (ADR 0028), unchanged.
- `ProtocolFriend` carries `try_make_panics` beside `make_panics`, since at `anything` the two constructors differ in
  what can panic.

## Rejected alternatives

- **A `try_make` that unwraps into `make`**: rewriting `make` on top of a reporting constructor would change `make`'s
  code at `anything` and the erasure the assembly tests check.
- **Calling the public `try_make` from integral friends**: `fn_try_make` removes it, and generated code does not call
  removable public functions.
- **A separate `fn_try_of` flag**: `of` and `try_of` share `fn_conv_of` below `anything` already; a second flag would
  add a removal no one asked for.
