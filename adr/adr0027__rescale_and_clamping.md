# ADR 0027: `Rescale` friends and clamping constructors

- Status: Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-10)
- Related: `typekin-macros/src/integral/rescale.rs` (`plan_rescale`, `rescale_make`, `rescale_source_hull`),
  `typekin-macros/src/integral/rescale_const.rs` (`__typekin_rescale`, `__typekin_rescale_muldiv`,
  `__typekin_rescale_hull`), `typekin-macros/src/zmachinery/zz_friend.rs` (`Capability::Rescale`),
  `typekin-macros/src/integral/items.rs` (`make_make_clamped`, `make_from_f64_clamped`, `clamp_hulls`),
  `typekin-macros/src/integral/float.rs` (`float_make_clamped`), `typekin-macros/src/domain/float.rs`
  (`ResolvedFloatDomain::interval`), `typekin-macros/src/integral/cfg.rs` (`Round`),
  `typekin-macros/src/integral/flags.rs` (`CLAMPED`, `NOMINAL_OFF`, the `FlagRow::preset_on` rows),
  `typekin-macros/src/bitflag.rs` (`override_nested`), `typekin-macros/src/duration.rs` (`make_from_count_clamped`,
  `count_hulls`), `typekin-macros/examples/my_rescale.rs`; ADR 0006, ADR 0007, ADR 0008, ADR 0010, ADR 0011, ADR 0012,
  ADR 0014, ADR 0016, ADR 0019, ADR 0022, ADR 0023, ADR 0024, ADR 0025, ADR 0026, ADR 0028, ADR 0029, ADR 0035, ADR 0038

## Context

Bounded integers often hold one quantity on different scales: a colour channel `0..=255`, a percentage `0..=100`.
Consumers convert by hand (`((v * 100 + 127) / 255) as u8`, then `try_make(..).expect(..)`), which is easy to get wrong
(intermediate overflow, rounding direction) and leaves an unproven `expect`. The same code clamps by hand
(`try_make(x.clamp(0.0, 100.0) as u8).ok()`, `try_from_count(n.clamp(1, 300_000)).unwrap()`), restating the domain.

Typekin already knows both hulls where they matter: a target's domain at expansion, a primitive's range at expansion,
and a typekin wrapper's API domain through the `Within` form it publishes (ADR 0026).

## Decision

### `Rescale`

``` rust
#[typekin::integral(domain = 0..=100)]
pub struct Percent(u8);

// No domain: the target's hull is all of `u8`.
#[typekin::integral(friend = _(Percent) -> Rescale)]
pub struct Channel(u8);

let full = Channel::rescale(Percent::try_make(100).unwrap()); // 255
```

- **A capability.** `friend = _(Source) -> Rescale` (also in lists and beside other capabilities) generates
  `Target::rescale(source) -> Target`, which maps the source's hull `[a, b]` linearly onto the target's `[c, d]`:
  `c + (v - a) * (d - c) / (b - a)`, rounded. It dispatches through a protocol trait (`Rescale`, sealed like the others,
  ADR 0024) whose `make` consumes the friend; it does not use the seal conversion, so the target's own primitive may be
  a `Rescale` friend beside its built-in `Rel`/`Math` friendship. A friend holding only `Rescale` gets the rescaled
  value as its seal conversion too, since it declares no other.
- **Hulls.** Both sides must be one interval at every pointer width (a form whose pieces hold exactly `span + 1`
  members; `__typekin_rescale_hull` decides it, at expansion and in generated constants alike):
  - the target's accepted validation (its raw type without a domain), decided at expansion; a single value is allowed
    (everything maps onto it). Otherwise the capability is an error:
    `` `Rescale` maps onto one interval, but the domain is not one interval `` (or the cause: callbacks, no form, an
    empty width);
  - a primitive source's whole type, at expansion (`usize`/`isize` per pointer width);
  - a wrapper source's published API form (`WITHIN_FORM`, ADR 0026) at the compiled width, in an associated constant
    `__TYPEKIN_RESCALE_{n}` that also holds the target's hull. It fails to compile, in ADR 0007's format, where the
    source publishes no form (callbacks, …: its own `WITHIN_NO_FORM` reason), has holes, or holds a single value (no
    scale): `cannot rescale Sparse onto Percent: the domain of Sparse is not one interval`. Non-generic targets force it
    during `cargo check` (`const _`), generic ones where `make` is instantiated, exactly as `Within` proofs.
- **Arithmetic.** Exact for every integer type up to `u128`/`i128`: values travel as two's-complement bits in a `u128`,
  distances are `wrapping_sub`, and `offset * target_span / source_span` (offset at most the source span, so the
  quotient at most the target span) multiplies in a `u128` where both spans fit 64 bits and otherwise divides the
  256-bit product bit by bit (`__typekin_rescale_muldiv`). The branch depends on constants only, so one path remains;
  nothing in the map can panic (wrapping operations, a constant nonzero divisor). `u64 → u8` never overflows, and
  `u128`/`i128` sources and targets are supported.
- **Rounding.** `round = half_away | floor | ceil`, default `half_away`, in the target's values: a tie rounds away from
  zero (down below zero), `floor` toward negative infinity, `ceil` toward positive infinity. It is a wrapper-wide key (a
  `Key` row, a `WrapperWide` field) applying to every `Rescale` friend of the type: the friend grammar has no per-friend
  keys, and one scale convention per type is the common case. `round` without a `Rescale` friend is an error at the key.
- **Construction.** Through `_rescaled`, which skips validation behind a `debug_assert!`
  (`typekin rescale proof violated`), on the storage path (ADR 0012), and the "Cannot fail validation" doc line on
  `rescale` and on each friend's `make`, naming the hull it maps from. `rescale` exists with and without `checked`
  (nothing can fail; ADR 0008), is `#[track_caller]` only where the storage's write test can panic (ADR 0019), and is
  `const` exactly where `of` is (`konst = nightly`: it calls the protocol trait; ADR 0010). It has no `try_make`
  counterpart (ADR 0024).
- **One engine.** The map and the hull check are `integral/rescale_const.rs`, compiled by typekin and emitted with its
  items private into each target; an `rt` target imports them from `rt::rescale` instead (ADR 0038).

### `Rescale` and the rest of the configuration

- `refine` on the target is an error: rescaling onto the accepted hull would change every result when `refine` widens,
  the scale `refine` promises to keep (ADR 0006); onto the API hull it would be unsound without validation.
- A source's hull is its API domain (`domain`, not `refine`), which holds every value it can hold, so a refined source
  is sound.
- Floats: a float target rejects the capability, and a float primitive source is an error
  (`` `Rescale` supports integer sources only ``); a float wrapper publishes no `Within` form.
- The bitflag root rejects it (`` `Rescale` belongs in the nested `integral = [...]` friend list ``); its value types
  take it there (ADR 0028). Text and duration know no such capability.
- An explicit conversion beside `Rescale` is an error
  (`` `Rescale` converts through the source's raw value; write `_(Source)` ``), as beside `Within`; `via Type` is
  accepted (ADR 0025), converting with `Into` and reading `Type`'s hull. `_(Self)`, the type's own name, and `via` the
  target are errors (`a type rescales onto itself unchanged; …`).
- `Rescale` implies nothing: in particular no `Make`, since `of` would cast the source, not scale it.

### Clamping constructors

- **`make_clamped(raw) -> Self`** on integers and floats: `raw` itself where valid, else the nearer end of the accepted
  domain's hull, built without validation behind a `debug_assert!` (`typekin clamp violated`). The clamp compares only
  against ends that are not the raw type's own, with per-width bodies where the hull differs (`usize`).
- **`from_f64_clamped(value: f64) -> Option<Self>`** on integers: rounded half away from zero (exactly, without
  `f64::round`, so `no_std` works: the whole part through `i64` below `2^52` in magnitude, already whole above), then
  cast (saturating), then clamped; `None` only for NaN, so the infinities clamp to the ends. It always rounds half away
  from zero; `round` governs `Rescale` only.
- **Where.** The accepted domain (`refine` where written: clamping into the values the type accepts) is one interval at
  every pointer width (`ValidationCfg::interval_hulls`). Not with holes, `valid` callbacks, no domain, or a width where
  the domain is empty: there they are dropped silently. An absent clamp has a reason in the domain's shape, not a gap in
  typekin's knowledge, so it is no error. `nominal` and `version` turn them off (`NOMINAL_OFF`), and so do circular
  profiles (no linear order); bitflag value types have none (a set of flags has no nearest value; `override_nested`
  clears them, ADR 0028); packed records keep only the integral core and have none (ADR 0029).
- **No flags.** Whether they exist is the profile's and the domain's alone (ADR 0014): `fn_make_clamped` and
  `fn_from_f64_clamped` are preset flags (`FlagRow::preset_on`), on unless a profile's preset turns them off, and no
  `with` or `without` names them. So every type that can have them does, like `MIN`/`MAX`. `from_f64_clamped` is
  integer-only.
- **Floats.** `make_clamped(raw: fNN) -> Self` where the domain's numbers are one interval and NaN is not a member
  (`ResolvedFloatDomain::interval`: every breakpoint candidate between the extremes is a member, both zeros included),
  clamping to `MIN`/`MAX` (`0.0..1.0` clamps `1.0` to its predecessor; an infinite end clamps nothing). NaN has no
  nearest value: it panics with the ingress message (`Unit: value not in 0.0..=1.0`), checked in every build
  (`Check::Guarded` with the NaN test), the rest only with debug assertions. Since it can panic, the `checked` profile
  leaves it out (ADR 0008).
- **Constness and attributes.** Both are `const` at `konst = stable` (the value group, as `next`) and stay `const` under
  `konst = read`, since they call no user code (ADR 0010). `#[must_use]` and `#[track_caller]` follow the shared rule
  (ADR 0019): the integer forms can panic only in the storage's write test; float `make_clamped` always tracks.
- **Shared with `saturating`.** The clamp statement and the hull ends are the ones the `saturating` profile uses for its
  results (ADR 0016).

### `from_count_clamped` on durations

- **Always, where it can be:** `pub const fn from_count_clamped(count: u64) -> Self`, `const` at `konst = stable`
  (`konst_value`) as `try_from_count` is, named from `DurationName` (ADR 0035). There is no flag: duration has no
  profiles, and the domain alone decides.
- **Where.** As `make_clamped`: where the domain is one interval at every pointer width (`interval_hulls` of the form,
  integral's check, in `count_hulls`); a domain with holes has none.
- **Without a domain** it follows how a duration bounds counts without one: `mins` and `hours` validate `..=max_count`,
  so it clamps to that cap (`u64::MAX / 60`, `u64::MAX / 3600`); the other units accept every `u64`, so it keeps every
  count. Both fall out of the validation's form, which is the implicit bound or the full `u64` range, with no special
  case; only its documentation says which (the "Cannot fail validation" line appears where a domain is written).
- **Body.** The count is clamped by comparisons only against ends that exist (no `count < 0`, no `count > u64::MAX`),
  then built behind a `debug_assert!` of the validation (`Check::DebugOnly`, integral's `CLAMP_VIOLATED` message),
  without validation in release builds. It cannot panic otherwise, so it has no `#[track_caller]`.
- **Inherent only**, as every duration constructor: a `UnitDuration` default could not see the domain's ends (ADR 0038).

## Rejected alternatives

- **A per-friend rounding syntax** (`-> Rescale(floor)` or a capability per mode). New grammar for a rare need;
  capabilities name permissions, not arithmetic options.
- **`Rescale` implying `Make`.** `of(channel)` would cast `200` to a percent `200`, the opposite of the friendship's
  meaning.
- **Mapping onto `refine`'s hull, or the API hull with validation.** The first changes results when `refine` widens; the
  second can panic on an infallible path.
- **Rejecting 128-bit spans.** A 256-bit division costs a loop only where a span exceeds 64 bits, decided by constants;
  every other case multiplies in a `u128`.
- **Float rounding (`f64` arithmetic) for the map.** Inexact beyond 53 bits.
- **A single-value source.** It has no scale to map from; a single-value target is accepted (a constant map).
- **Clamping opt-in.** Clamping is wanted wherever the domain is one interval.
- **User flags for the clamping constructors** (`fn_make_clamped`, `fn_from_f64_clamped`, duration's
  `fn_from_count_clamped`; on by default, `without` removing one, an explicit `with` an error where the domain is no
  interval). Profiles decide which items a type has, not one flag per item (ADR 0022), and the explicit-request errors
  had nothing left to check.
- **An error where the domain is no interval.** Every holey domain would then have to opt out.
- **Float `make_clamped` returning `Option`.** A different signature from the integer form for the one input that is a
  bug in practice; `of` already panics on NaN.
- **Mapping NaN to an end.** Arbitrary, and hides the bug.

## Consequences

- Every integral and float wrapper whose accepted domain is one interval has `make_clamped` (integers also
  `from_f64_clamped`), unless its profile is `nominal`, `version`, or circular (or, on a float, `checked`), and every
  duration whose domain is one interval (or that has none) `from_count_clamped`; bitflag value types and packed records
  have none. A user item of the same name conflicts and is renamed.
- A wrong hull proof or a wrong map stores an invalid value in release builds (undefined behavior under
  `unsafe_code = allow`, ADR 0011), as for `Within`; the `debug_assert!`s, the exhaustive 8-bit e2e sweeps against an
  `f64` reference, the wide boundary tests, and the 256-bit division sweep guard it.
- Tests: `typekin-macros/src/ztests/e2e/test_rescale.rs` (each rounding mode over every 8-bit source value, unsigned and
  signed, primitive and wrapper sources; `u64`, `i64`, `u128`, `i128`, `usize` sources; a `u128` target; `via`, `Within`
  beside `Rescale`, a generic target, a bitflag value, `checked`), `typekin-macros/src/ztests/e2e/test_clamped.rs` (both
  ends, `refine`, `checked`, constness, NaN and infinities, floats, absence on holes, callbacks, no domain, `nominal`,
  circular, bitflag values, a checked float), compile-fail cases in `typekin-macros/src/ztests/e2e/fx_compile_fail.rs`
  (a source with holes, of one value, no `Make`, a generic target), and the diagnostics, tokens, and arithmetic in
  `typekin-macros/src/ztests/unit/t_integral_rescale.rs`.
