# ADR 0073: One `nightly` flag and the `step` profile

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/integral/cfg.rs` (`IntegralFlag::Nightly`, `Cfg::settle_nightly`, `settle_step`,
  `settle_pattern_storage`), `typekin-macros/src/integral/profile.rs` (`ProfileKind::Step`),
  `typekin-macros/src/integral/impls.rs` (`Maker::plan_step`, `make_range`), `typekin-macros/src/domain/float.rs`
  (`MathProvider`); ADR 0062 (`konst` is the only constness setting)

## Context

Three settings generated code that only a nightly toolchain compiles, each opted into on its own and each failing in
rustc, not at the key, when the feature gate was missing: `with = range` (`core::iter::Step`, `step_trait`),
`storage = pattern` (`pattern_type!`, `pattern_types`), and `math = nightly` (`::core::fNN::math`, `core_float_math`).
ADR 0062 already folded the per-group nightly constness into `konst = nightly`. The owner's decision: put the rest of
the nightly-only output behind one flag, and keep `konst = nightly` separate, since a caller may want nightly items
without nightly constness or the reverse.

## Decision

- `with = nightly` (integral, its entry points, float; off by default) permits every nightly-only item that is no
  constness:
  - `Step`, which the `step` profile asks for: a modifier like `checked` that selects no arithmetic and combines with
    any profile in a list (`profile = [sequential, step]`); fixed-profile macros take no `profile`. Without the profile
    there is no `Step`; `range` is a preset flag that `with` cannot name. The profile is an error, at its name, without
    `with = nightly`, beside a circular profile, on a float, and where `checked` would report a step's failure, which
    `Step::forward` cannot return; at the first callback beside `valid` callbacks; and at the domain where the accepted
    domain is not one interval at every pointer width. Over such an interval the raw steps between two valid values are
    all valid, so the primitive's `steps_between` counts them; past the domain `forward_checked` is `None`,
    `forward_overflowing` stops at the end with the flag set (saturating, which keeps `Step`'s fold invariant), and
    `forward` fails as the profile's arithmetic does.
  - On a float, `::core::fNN::math` as the math provider, with `float_math` on unless `without = float_math`. `math`
    takes `core | std`; `math` beside `with = nightly` is an error at `math`.
  - `storage = pattern` is an error without it.
- `konst = nightly` is unchanged and independent.

## Consequences

- One flag shows, and one `without` removes, everything unstable a type's output uses besides constness.
- `Step` is asked for by name, so `with = nightly` for pattern storage or float math adds no `Step` and needs no
  `step_trait`, and a type that cannot step fails at expansion rather than where a range is iterated.
- ADR 0011's rule that any validation excludes `Step` is narrowed to holes and callbacks.
- A checked, counter, limit, or saturating type that steps is written with `integral`:
  `#[typekin::integral(profile = [counter, step], with = nightly)]`.

## Rejected alternatives

- **Cut the three features.** `Step` and pattern storage give what nothing on stable can, and `core::fNN::math` is the
  only float math under `no_std`.
- **Fold them into `konst = nightly`.** Constness and unstable items are separate choices.
- **`with = nightly` alone adds `Step` wherever a type can step.** Tried first: a type that could not step got none
  silently, and every nightly type gained a `Step` impl whose feature gate its crate then needed.
