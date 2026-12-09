# ADR 0054: Duration domain constants and the runtime's `Bounded`

- Status: Accepted; operator, counter, clamping, and `map` flags superseded by ADR 0068
- Date: 2026-12-02
- Related: `src/duration.rs` (`DurationFlag::DomainConsts`, `FnFromCountClamped`, `DurationName::MinConst`, `MaxConst`,
  `DomainConst`, `FromCountClampedFn`, `Cfg::unwritten`, `domain_consts`, `make_from_count_clamped`, `count_hulls`,
  `make_bounds`, `make_rt`), `src/rt/base.rs` (`DomainConsts`, `Rt::bounded`), `src/integral/items.rs` (`domain_consts`,
  `make_domain_consts`, `int_bounds`, `CLAMP_VIOLATED`), `src/integral/float.rs` (`float_bounds`),
  `src/integral/impls.rs` (`make_rt_bounded`), `src/integral/rescale.rs` (`interval_hull`), `src/rt/render/traits.rs`
  (`Bounded`), `typekin-rt/src/zz_gen_*.rs`, `examples/my_duration.rs`; ADR 0043 (`MIN`, `MAX`, `DOMAIN`), ADR 0047
  (`duration`), ADR 0049 (clamping constructors), ADR 0051 (runtime traits)

## Context

A downstream crate abstracts `raw`, `try_make`, `MIN`, and `MAX` over several wrappers, durations among them, with a
hand-written trait. Two pieces were missing:

- `duration` published neither its domain nor a clamping constructor. ADR 0047 listed `MIN`, `MAX`, and `DOMAIN` as "not
  generated ... can be added without changing the above"; the consumer clamps by hand
  (`try_from_count(n.clamp(1, 300_000)).unwrap()`), restating the domain.
- `typekin-rt` has `Typekin` (`Raw`, `raw`, `try_construct`) but no trait for the published domain, so generic code
  cannot name `T::MIN` or `T::MAX`.

## Decision

### `MIN`, `MAX`, and `DOMAIN` on a duration

- **Flag `domain_consts`** (`FlagRow::on`) with integral's semantics (ADR 0043): published where a domain is written,
  silently absent without one, and an explicit `with = domain_consts` without a domain is an error at the flag.
- **The implicit bound is no domain.** Without a `domain`, `mins` and `hours` validate `..=max_count` (ADR 0047), which
  the user did not write. It publishes nothing (`Cfg::unwritten`), so `DOMAIN` is always text the user wrote and
  `MIN`/`MAX` mean "the domain's ends", never a `Duration` limit.
- **Values.** `MIN` and `MAX` are `Self(Duration::from_*(count))` of the least and greatest count of the resolved `u64`
  domain's `Within` form (`ValidationCfg::lowest`/`highest`, the same machinery as integral's), built without
  validation. `DOMAIN` is `ValidationCfg::domain_text()`, the text the failure messages already use. A count is
  width-independent, so in practice one group of pointer widths; the per-width grouping is kept because it is the shared
  emitter's.
- **Failure.** A domain without a form (`count_ones in {3}`) cannot be bounded: the default flag is then an error at the
  domain asking for `without = domain_consts`, an explicit one at the flag, worded as integral's. Durations have no
  `valid` callbacks, so no other cause exists.
- **No collision check.** A duration is a struct; no variant can take these names.

### `from_count_clamped`

- **Flag `fn_from_count_clamped`** (`FlagRow::on`): `pub const fn from_count_clamped(count: u64) -> Self`, `const` by
  `konst_value` as `try_from_count` is, named from `DurationName`.
- **Where.** It follows `make_clamped` (ADR 0049): it exists where the domain is one interval at every pointer width
  (`interval_hull` of the form, integral's check); a domain with holes drops it by default, and an explicit
  `with = fn_from_count_clamped` is then an error at the flag.
- **Without a domain** it is defined consistently with how duration bounds counts without one: `mins` and `hours`
  validate `..=max_count`, so it clamps to that cap (`u64::MAX / 60`, `u64::MAX / 3600`); the other units accept every
  `u64`, so it keeps every count. Both fall out of the validation's form, which is the implicit bound or the full `u64`
  range, with no special case.
- **Body.** The count is clamped by comparisons only against ends that exist (no `count < 0`, no `count > u64::MAX`),
  then built behind a `debug_assert!` of the validation (`Check::DebugOnly`, integral's `CLAMP_VIOLATED` message),
  without validation in release builds. It cannot panic otherwise, so it has no `#[track_caller]`.
- **Inherent only.** Duration constructors stay inherent (ADR 0051); it is no `UnitDuration` method.

### The runtime's `Bounded`

```rust
/// The published domain of a wrapper (ADR 0043).
pub trait Bounded: Typekin {
    const MIN: Self;
    const MAX: Self;
    const DOMAIN: &'static str;
}
```

- **Rendered with `Typekin` and `Construct`** by `rt::render::traits::traits` into both runtime modules, and listed in
  `rt::prelude`. It has constants only, so a `const trait` adds nothing: both modules declare a plain trait, and its
  impls are never `const impl` whatever `konst_rt` says.
- **Implemented wherever the inherent constants are published** under `with = rt`: integral (every profile), float,
  duration, and bitflag value types with `integral = [with = domain_consts]`. Where `domain_consts` is off or there is
  no domain, there is no impl.
- **One owner.** `rt::base::DomainConsts` holds the domain text and the least and greatest value per group of pointer
  widths. Integral, float, and duration build it once; `DomainConsts::inherent` writes the inherent constants and
  `Rt::bounded` the trait impl, gated on the pointer widths that have bounds, each family supplying only its impl header
  (integral's generics, duration's plain `impl`). `rt_path` is respected through `Rt::item`.
- **Bodies are the same tokens, not references.** "Impls write their bodies from the storage" (ADR 0051) holds for
  constants as far as constants allow: the trait's `MIN` is the same construction expression as the inherent one
  (`Self(…)` through the storage path), never `Self::MIN`. A reference would also compile, but it couples the impl to
  the inherent name (a chosen name, or a width where the inherent constant is absent, would resolve to the trait's own
  constant and cycle). The cost is the expression emitted twice; it is a constant, so there is no runtime cost.
- **Inherent constants stay.** `Bounded` is an addition, not a move: `MIN`, `MAX`, and `DOMAIN` stay inherent under
  `rt`, and inherent items win name resolution, so `Type::MIN` is unaffected by the prelude import.

## Consequences

- `Timeout::MIN`, `Timeout::MAX`, `Timeout::DOMAIN`, and `Timeout::from_count_clamped(n)` exist for
  `#[typekin::duration(unit = millis, domain = 1..=300_000)]`, and
  `fn span<T: typekin::rt::Bounded>() -> (T::Raw, T::Raw)` is usable over rt integral, float, duration, and bitflag
  value wrappers with a domain.
- A duration whose domain has no form (`count_ones`, …) now needs `without = domain_consts`, as an integral one does.
- Every duration with a domain gains three constants and `from_count_clamped`; every rt wrapper with published constants
  gains a `Bounded` impl. Stale expansions: `examples/my_duration_exp.rs`, `examples/my_rt_exp.rs`.
- Inherent integral and float constants keep their tokens and order; only their emission moved into `DomainConsts`.

## Rejected alternatives

- **Publishing the implicit `mins`/`hours` bound.** It would make `DOMAIN` a string the user never wrote and `MAX` a
  `Duration` limit rather than a domain end; `from_count_clamped` already covers clamping to it.
- **`Bounded` as a `const trait`.** Associated constants are usable in `const` contexts without it; a `const trait`
  would only split the modules for nothing.
- **`from_count_clamped` on `UnitDuration`.** Duration constructors stay inherent (ADR 0051), and a runtime default
  could not see the domain's ends.
