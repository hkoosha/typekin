# ADR 0049: `Rescale` friends and clamping constructors

- Status: Accepted (implemented)
- Date: 2026-11-29
- Related: `src/integral_rescale.rs` (`plan_rescale`, `interval_hulls`,
  `rescale_make`, `make_rescale`, `make_rescaled`, `make_rescale_hulls`,
  `ekran_rescale`), `src/integral_rescale_const.rs` (`__typekin_rescale`,
  `__typekin_rescale_muldiv`, `__typekin_rescale_hull`), `src/zz_friend.rs`
  (`Capability::Rescale`, `RescaleMake`, `check_within`, `check_via`),
  `src/integral_friend.rs` (`protocol_capabilities`, `protocol_friend`),
  `src/integral_items.rs` (`make_make_clamped`, `make_from_f64_clamped`,
  `clamped_items`), `src/float.rs` (`float_make_clamped`),
  `src/zz_domain_float.rs` (`ResolvedFloatDomain::interval`),
  `src/integral_cfg.rs` (`Round`, `WrapperWide::round`,
  `IntegralFlag::FnMakeClamped`, `FnFromF64Clamped`, `CLAMPED`,
  `IntegralName::Rescale*`, `MakeClampedFn`, `FromF64ClampedFn`),
  `src/zz_lib.rs` (`Key::Round`), `examples/my_rescale.rs`; PLAN.md P5; ADR 0008
  (friendship), ADR 0015 (constness), ADR 0024 (`Within`), ADR 0028
  (`panic_at`), ADR 0035 (messages), ADR 0036 (`enforcement`), ADR 0041
  (`refine`), ADR 0042 (`via`), ADR 0043 (`MIN`/`MAX`)

## Context

Bounded integers often hold one quantity on different scales: a colour channel
`0..=255`, a percentage `0..=100`. Consumers convert by hand
(`((v * 100 + 127) / 255) as u8`, then `try_make(..).expect(..)`), which is easy
to get wrong (intermediate overflow, rounding direction) and leaves an unproven
`expect`. The same code clamps by hand
(`try_make(x.clamp(0.0, 100.0) as u8).ok()`).

Typekin already knows both hulls where they matter: a target's domain at
expansion, a primitive's range at expansion, and a typekin wrapper's API domain
through the `Within` constants it publishes (ADR 0024).

## Decision

### `Rescale`

- **A capability.** `friend = _(Source) -> Rescale` (also in lists and beside
  other capabilities) generates `Target::rescale(source) -> Target`, which maps
  the source's hull `[a, b]` linearly onto the target's `[c, d]`:
  `c + (v - a) * (d - c) / (b - a)`, rounded. It dispatches through a protocol
  trait (`Rescale`, sealed like the others) whose `make` consumes the friend; it
  does not use the seal conversion, so the target's own primitive may be a
  `Rescale` friend beside its built-in `Rel`/`Math` friendship. A friend holding
  only `Rescale` gets the rescaled value as its seal conversion too, since it
  declares no other.
- **Hulls.** Both sides must be one interval at every pointer width (a form
  whose pieces hold exactly `span + 1` members; `__typekin_rescale_hull` decides
  it, at expansion and in generated constants alike):
  - the target's accepted validation (its raw type without a domain), decided at
    expansion; a single value is allowed (everything maps onto it);
  - a primitive source's whole type, at expansion;
  - a wrapper source's published API form (`__TYPEKIN_WITHIN_V1_FORM`) at the
    compiled width, in an associated constant `__TYPEKIN_RESCALE_{n}` that also
    holds the target's hull. It fails to compile, in ADR 0035's format, where
    the source publishes no form (`lax`, callbacks, …: its own reason), has
    holes, or holds a single value (no scale):
    `cannot rescale Sparse onto Percent: the domain of Sparse is not one interval`.
    Non-generic targets force it during `cargo check` (`const _`), generic ones
    where `make` is instantiated, exactly as `Within` proofs.
- **Arithmetic.** Exact for every integer type up to `u128`/`i128`: values
  travel as two's-complement bits in a `u128`, distances are `wrapping_sub`, and
  `offset * target_span / source_span` (offset at most the source span, so the
  quotient at most the target span) multiplies in a `u128` where both spans fit
  64 bits and otherwise divides the 256-bit product bit by bit. The branch
  depends on constants only, so one path remains; nothing in the map can panic
  (wrapping operations, a constant nonzero divisor). `u64 → u8` therefore never
  overflows, and `u128`/`i128` sources and targets are supported, not rejected.
- **Rounding.** `round = half_away | floor | ceil`, default `half_away`, in the
  target's values: a tie rounds away from zero (down below zero), `floor` toward
  negative infinity. It is a wrapper-wide key (a `Key` row, a `WrapperWide`
  field, rejected in facets), applying to every `Rescale` friend of the type,
  and an error without one.
- **Construction.** Through `_rescaled`, which skips validation behind a
  `debug_assert!` (`typekin rescale proof violated`), the storage path, and the
  "Cannot fail validation" doc line on `rescale` and on each friend's `make`.
  `rescale` exists at every `panic_at` level (nothing can fail) and is `const`
  like `of` (`konst_of`, nightly const traits).
- **Interactions.**
  - `refine` on the target is an error: rescaling onto the accepted hull would
    change every result when `refine` widens, the scale `refine` promises to
    keep (ADR 0041); onto the API hull it would be unsound without validation.
  - A source's hull is its API domain (`domain`, not `refine`), which holds
    every value it can hold, so a refined source is sound.
  - `enforcement = lax`: a `lax` source publishes no form and is rejected; a
    `lax` target is fine (its result is valid by construction).
  - Floats: a float target (`FLOAT` policy) and a float primitive source are
    errors; a float wrapper publishes no `Within` constants.
  - Facets reject it (operators only); the bitflag root rejects it ("belongs in
    the nested `integral = [...]`"), whose value types take it; text knows no
    such capability.
  - An explicit conversion beside `Rescale` is an error (it reads the raw value,
    as `Within` does); `via Type` is accepted (ADR 0042), converting with `Into`
    and reading `Type`'s hull; `_(Self)`, the type's own name, and `via` the
    target are errors.
  - `Rescale` implies nothing: in particular no `Make`, since `of` would cast
    the source, not scale it.

### Clamping constructors

- `make_clamped(raw) -> Self`: `raw` itself where valid, else the nearer end of
  the domain's hull, built without validation behind a `debug_assert!`
  (`typekin clamp violated`). `from_f64_clamped(f64) -> Option<Self>` on
  integers: rounded half away from zero (exactly, without `f64::round`, so
  `no_std` works: whole part through `i64` below `2^52`, already whole above),
  then cast (saturating), then clamped; `None` only for NaN, so the infinities
  clamp to the ends.
- **Where.** The accepted domain (`refine` where written: clamping into the
  values valid now) is one interval at every pointer width, with per-width
  bodies where the hull differs (`usize`). Not with holes, `valid` callbacks, no
  domain, a width where the domain is empty, the `nominal` profile
  (`NOMINAL_OFF`), circular profiles (denied: no linear order), bitflag value
  types unless they ask (a set of flags has no nearest value; as
  `domain_consts`), or packed records (generated callback).
- **Flags.** `fn_make_clamped` and `fn_from_f64_clamped`, `FlagRow`s on by
  default, so every type that can have them does, like `MIN`/`MAX`. Where they
  cannot be generated the default drops them silently, unlike `domain_consts`
  (ADR 0043): an absent clamp has a reason in the domain's shape, not a gap in
  typekin's knowledge, and erroring would make every holey domain write
  `without = ..`. An explicit `with = fn_make_clamped` there is an error naming
  the reason; `without` removes one. `fn_from_f64_clamped` is integer-only
  (`INT_ONLY_FLAGS`).
- **Floats.** `make_clamped(raw: fNN) -> Self` where the domain's numbers are
  one interval and NaN is not a member (`ResolvedFloatDomain::interval`: every
  breakpoint candidate between the extremes is a member, both zeros included),
  clamping to `MIN`/`MAX` (`0.0..1.0` clamps `1.0` to its predecessor; an
  infinite end clamps nothing). NaN has no nearest value: it **panics** with the
  ingress message (`Unit: value not in 0.0..=1.0`), checked in every build
  (`Check::Guarded` with the NaN test), the rest only with debug assertions.
  Since it can panic, `panic_at` below `anything` leaves it out, and asking for
  it there is an error.
- **Constness and attributes.** `const` by `konst_value` (stable), as `next`.
  `#[must_use]` and `#[track_caller]` by `FnAttrs`: the integer forms can panic
  only in the storage's write test; float `make_clamped` always tracks.

## Deviations from PLAN.md P5

- `round` is wrapper-wide, not per friend: the friend grammar has no per-friend
  keys (AGENTS.md), and one scale convention per type is the common case.
- `from_f64_clamped` always rounds half away from zero, as P5 says; `round`
  governs `Rescale` only.
- P5 proposes clamping on float wrappers without saying what NaN does: float
  `make_clamped` panics on NaN (documented), keeping the `-> Self` signature P5
  gives.
- P5 lists "a single-interval domain on both sides": a single-value target is
  accepted (a constant map), a single-value source is rejected.

## Rejected alternatives

- **A per-friend rounding syntax** (`-> Rescale(floor)` or a capability per
  mode). New grammar for a rare need; capabilities name permissions, not
  arithmetic options.
- **`Rescale` implying `Make`.** `of(channel)` would cast `200` to a percent
  `200`, the opposite of the friendship's meaning.
- **Mapping onto `refine`'s hull, or the API hull with validation.** The first
  changes results when `refine` widens; the second can panic on an infallible
  path.
- **Rejecting 128-bit spans.** A 256-bit division costs a loop only where a span
  exceeds 64 bits, decided by constants; every other case multiplies in a
  `u128`.
- **Float rounding (`f64` arithmetic) for the map.** Inexact beyond 53 bits.
- **Clamping opt-in.** P5 asks for them wherever the domain is one interval; a
  default-on flag gives that, `without` removes it.
- **Float `make_clamped` returning `Option`.** A different signature from the
  integer form for the one input that is a bug in practice; `of` already panics
  on NaN.
- **Mapping NaN to an end.** Arbitrary, and hides the bug.

## Consequences

- Every integral and float wrapper whose domain is one interval gains
  `make_clamped` (integers also `from_f64_clamped`); a user item of either name
  conflicts and needs `without = fn_…`. Every checked-in expansion of such a
  type is stale.
- A wrong hull proof or a wrong map stores an invalid value in release builds
  (undefined behavior under `unsafe_code = allow`), as for `Within`; the
  `debug_assert!`s, the exhaustive 8-bit e2e sweeps against an `f64` reference,
  the wide boundary tests, and the 256-bit division sweep in
  `src/unit/t_integral_rescale.rs` guard it.
- Tests: `src/e2e/test_rescale.rs` (each rounding mode over every 8-bit source
  value, unsigned and signed, primitive and wrapper sources; `u64`, `i64`,
  `u128`, `i128`, `usize` sources; a `u128` target; `via`, `Within` beside
  `Rescale`, a generic target, a bitflag value, `panic_at = nothing`, `lax`),
  `src/e2e/test_clamped.rs` (both ends, `refine`, `panic_at`, constness, NaN and
  infinities, floats, absence on holes, callbacks, no domain, `nominal`,
  circular, bitflag values, `without`), compile-fail cases for a source with
  holes, of one value, `lax`, no `Make`, and a generic target, a `no_std` case,
  and the diagnostics in `src/unit/t_integral_rescale.rs`.
