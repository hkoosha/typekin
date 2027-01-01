---
type: governance
title: "Configuration"
description: "Accepted keys, item attributes, flag resolution and unsafe-code precedence."
sources:
  - resource: "typekin macro configuration and attribute checks, and workspace manifests"
---
# Configuration

## Accepted keys and attributes

- Reject duplicate and unknown configuration explicitly. Preserve accepted syntax unless making an intentional breaking
  change, which needs no compatibility of any kind (see [compatibility](agents.md#compatibility-before-10)).
- Unsupported attributes and combinations must produce a targeted macro diagnostic, not be ignored or silently
  downgraded.
- A typekin type accepts a key exactly where it uses it and lets its value change something; a key it does not use, or
  whose value it does not let the caller choose there, is an error at the key. This is the one rule for which family or
  site takes which key: do not record per-family lists of rejected keys elsewhere, and when a family starts using a key,
  it accepts it. What the build decides (`unsafe`, nightly facilities) is no key.
- An annotated item takes only the attributes typekin handles (integral and its entry points, float, text, bitflag,
  packed; `tree` and `friend` items are not checked). rustc hands typekin every attribute below its own, and inert ones
  above it, as the item's attributes, so one shared check (`machinery::lib::check_attributes`, after `take_derive`)
  sees them all: doc comments and lint attributes (`allow`, `expect`, `warn`, `deny`, `forbid`) on the item, its fields,
  and its variants (packed fields: doc comments and their position), and on the item `#[derive]` of a standard trait
  only where the family's `ITEM_ATTRS` row names the flag of typekin's own and that flag is off (`without = debug`
  beside `#[derive(Debug)]`). Anything else, a `#[repr]` or another macro's attribute or derive included, is an error:
  it could reshape the type or build it without validation.

## Resolution

Resolve each option at its owning layer. Follow [overlay precedence](../domains/overlays.md), [forward groups](../domains/numeric-api.md#forward-groups), [constness](../domains/constness.md) and [mode selection](../domains/facets.md). The [emission tables](emission.md) own names and defaults. Use [consumer checks](testing.md) for resolved behavior and unit tests for targeted macro errors.

- Reject a repeated flag or a `with`/`without` conflict at the second occurrence within the same layer. A setting on
  a different layer participates in precedence, not duplicate detection.
- For integral and float groups, settle prerequisites on the resolved configuration. Drop an unavailable default,
  reject an explicit `with` at the flag with the reason, and accept `without` for a selectable group already absent.
  Use `Cfg::deny_flags` so losing a prerequisite cannot silently cancel an explicit request.
- Accept `konst = true` although it is the default, and `konst = false` on a declaration where it changes nothing.
- A Cargo feature permits; the declaration asks. What exists only with a feature (`step`, `pattern_storage`,
  `math = core`) is an error at its name that says which feature to enable. Features are constants of `typekin-macro`
  (`machinery::lib::NIGHTLY`, `UNSAFE`): generation reads those, never `cfg!(feature = ..)`. Users enable them on
  `typekin`, which forwards them. Cargo unifies them over the graph, so each counts for every typekin type of the
  build: another feature that changes generated code needs an ADR.

## Unsafe-code precedence

`UNSAFE` is the Cargo feature `unsafe` unless the environment variable `TYPEKIN_NO_UNSAFE` forbids it (precedence: the
variable, then the feature, which is off by default). It holds for every typekin type of every crate in the build. No
key and no lint level changes it. Integers use every permitted form (`storage::generates_unsafe`); on `text`, `packed`
and floats it decides only U8.

The feature's cost is unification: one crate enabling `typekin/unsafe` switches it on for all, and a crate with
`#![forbid(unsafe_code)]`, which the macro cannot see, then fails at its types' names. A published library leaves the
feature to the application.

The variable is the builder's veto, set in CI, for a certification build, or in the workspace's own
`.cargo/config.toml` `[env]`, which Cargo applies only to the build at hand, never to dependents, so a published crate
cannot impose it. `NO_UNSAFE` reads it with `option_env!` when `typekin-macro` itself compiles. rustc records the read
in the crate's dep-info and Cargo tracks it, so changing the variable rebuilds `typekin-macro` and re-expands every
dependent without a build script. Unset and `0` have no effect and `1` forbids `unsafe`; any other value, the empty one
included, fails the build of `typekin-macro` (`forbids_unsafe`). Never read the variable during expansion (untracked on
stable; `proc_macro::tracked_env` is nightly-only); `RUSTFLAGS --cfg` does not reach proc macros under `--target`.

Safe and unsafe builds differ in cost, not in proofs: in a safe build small domains get no automatic enum, narrow storage
loses its enum (`Option` may grow), packed fields validate at run time, and reads and arithmetic are checked. Nothing
vouches, so every `friend` is checked like a `mapped` type. No declaration compiles in only one of the two because of a
vouch. Two requests do depend on the build: `pattern_storage` exists only with `unsafe` (the error names
`TYPEKIN_NO_UNSAFE` when that is the cause), and `with = as_ref` on a small domain needs `plain_storage` where the
automatic enum applies. The disabled CI definition includes checks with the variable set. `typekin-facet` has no
`unsafe`, and `typekin-proof` only declares `vouched()`.

See [proof safety](proof-safety.md) for the permitted unsafe forms, the fully safe path and evidence requirements.
