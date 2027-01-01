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
  it accepts it. What the build decides (nightly facilities, the last word on `unsafe`) is no key, and a type's own
  permission for `unsafe` is an overlay, not a key.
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
  `math = core`) is an error at its name that says which feature to enable. The one feature that changes generated code,
  `nightly`, is a constant of `typekin-macro` (`machinery::lib::NIGHTLY`): generation reads that, never
  `cfg!(feature = ..)`. Users enable it on `typekin`, which forwards it. Cargo unifies features over the graph, so it
  counts for every typekin type of the build: another feature that changes generated code needs an ADR.

## Unsafe-code precedence

Generated code is safe unless the type has the overlay `unsafe` (`TypeWide::unsafe_requested`), and the environment
variable `TYPEKIN_UNSAFE` overrules the overlays of every typekin type of every crate in the build (ADR 0011;
precedence: the variable, then the overlay). No other key and no lint level changes it. `machinery::lib::UNSAFE_POLICY`
holds the value:

| `TYPEKIN_UNSAFE` | `UnsafePolicy` | Which types use `unsafe` |
| --- | --- | --- |
| unset, empty, only spaces, `auto` | `Auto` | those with the overlay |
| `always_forbidden` | `AlwaysForbidden` | none |
| `always_required` | `AlwaysRequired` | every one |

Any other value fails the build of `typekin-macro` (`UnsafePolicy::of`); spaces around a value do not count. Generation
asks `TypeWide::generates_unsafe` or `allows_unsafe(requested)`, never the overlay alone. Integers use every permitted
form (`Cfg::generates_unsafe`); on `text`, `packed` and floats the answer decides only U8. A bitflag takes the overlay on
the root, and `TypeWide::embed` passes it on to the value type. Which sites take the overlay, and with what beside it,
is in [overlays](../domains/overlays.md#layers-and-defaults).

The variable belongs to whoever builds: on the command line, in CI, for a certification build, or in the workspace's own
`.cargo/config.toml` `[env]`, which Cargo applies only to the build at hand, never to dependents, so a published crate
cannot impose it. `UNSAFE_POLICY` reads it with `option_env!` when `typekin-macro` itself compiles. rustc records the
read in the crate's dep-info and Cargo tracks it, so changing the variable rebuilds `typekin-macro` and re-expands every
dependent without a build script. Never read the variable during expansion (untracked on stable;
`proc_macro::tracked_env` is nightly-only); `RUSTFLAGS --cfg` does not reach proc macros under `--target`.

Safe and unsafe output differ in cost, not in proofs: in safe output a small domain gets no automatic enum, narrow
storage loses its enum (`Option` may grow), and reads and arithmetic are checked. The type does not vouch, so as a
`friend` it is checked like a `mapped` type, and a packed record with such a field validates at run time. No declaration
compiles in only one of the two because of a vouch. Two requests do depend on the answer:

- `pattern_storage` has no safe form. `Cfg::settle_pattern_storage` rejects it, in this order, under `always_forbidden`
  (the error names the variable), without the `nightly` feature, and without the overlay (unless `always_required`).
- `with = as_ref` on a small domain is an error naming `plain_storage` where the type's own overlay leads to the
  automatic enum. Under `always_required` a type without the overlay that explicitly asks for it keeps its primitive
  (`Cfg::settle_enum_storage`), so the variable does not break it. A default `AsRef` still gives way to the enum.

Under `always_required`, `Option` sizes can change, and a crate with `#![forbid(unsafe_code)]`, which the macro cannot
see, fails at its types' names. `typekin-facet` has no `unsafe`, and `typekin-proof` only declares `vouched()`.

See [proof safety](proof-safety.md) for the permitted unsafe forms, the fully safe path and evidence requirements.
