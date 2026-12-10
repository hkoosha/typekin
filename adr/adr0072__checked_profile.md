# ADR 0072: The `checked` profile

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/integral/profile.rs` (`ProfileKind::Checked`, `ProfileSpec::checked`,
  `Profile::checks`), `typekin-macros/src/integral/cfg.rs` (`Cfg::resolve`, `PanicAt`, `translate`,
  `settle_panic_at`); amends ADR 0061

## Context

ADR 0061 left the wrapper-wide key `panic_at = anything | nothing`: at `nothing` operators return `Result`, every
failure is checked in every build, and a form that would have to panic is left out. With `enforcement` gone (ADR 0071)
it was the last key besides the profiles that shaped what operations do on failure, and profiles already decide which
operations exist and how they compute. The owner's decision: replace the key with a profile, combinable with the others.

## Decision

- `checked` is a profile. Its row selects no arithmetic, presets nothing, and grants the primitive nothing new; it only
  marks the type (`ProfileSpec::checked`), and `Cfg::resolve` sets the internal `PanicAt::Nothing` when any listed
  profile is `checked`. Everything downstream (`translate`, `Maker::compute`, the denials of `settle_panic_at`) is
  unchanged.
- It combines with any profile in either order: `[sequential, checked]` and `[checked, sequential]` are the same type.
  Floats accept it beside `int` and `point`.
- `panic_at` is no key: `panic_at = …` is an unknown attribute in every family.
- Diagnostics name "the `checked` profile" where they named `panic_at = nothing`.

## Consequences

- A fixed-profile macro takes no `profile`, so a checked counter, limit, or saturating type is written with
  `integral`: `#[typekin::integral(profile = [counter, checked])]`.
- Bitflag's `integral = [..]` (default profile only) and `version` (no profile) have no checked form; neither had a use
  for it.
- `PanicAt` stays as the internal value every emitter reads; no code branches on the profile itself.

## Rejected alternatives

- **A `#[typekin::checked]` entry point.** Every other profile would then need a checked twin.
- **Keep the key beside the profile.** Two spellings of one setting.
