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
  site takes which key: do not record per-family lists of rejected keys elsewhere, and when a family starts using a key
  (as `text` and `packed` did with `unsafe_code`, which decides whether they vouch), it accepts it.
- An annotated item takes only the attributes typekin handles (integral and its entry points, float, text, bitflag,
  packed; `tree` and `friend` items are not checked). rustc hands typekin every attribute below its own, and inert ones
  above it, as the item's attributes, so one shared check (`zmachinery::lib::check_attributes`, after `take_derive`)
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
- A supported `konst` milestone selects a compiler baseline even on a declaration where it enables no additional
  constant calls. Do not reject it as unused.

## Unsafe-code precedence

The default comes from the declaring crate's lint level on rustc's command line: the macro runs inside rustc and reads
its process arguments (`std::env::args`, an `@path` argument file expanded), where Cargo passes the package's
`[lints.rust] unsafe_code` (following `[lints] workspace = true` to `[workspace.lints.rust]`) as `--forbid=unsafe_code`
and the like, ordered by priority, and `RUSTFLAGS` adds its own; the last level given holds. Any level but `allow`
makes `deny` the default for every typekin type in the crate, `allow` or no level keeps `allow`, and the per-type key
overrides it (`Cfg::generates_unsafe`; `StoragePlan::unchecked`). The macro parses no manifest and depends on no TOML
crate. A macro host other than rustc (rust-analyzer's server) has no such arguments and expands with `allow`. The
default is not a Cargo feature: feature unification would change other crates' types.

The kill switch is the environment variable `TYPEKIN_NO_UNSAFE`, set by whoever builds (CI, a certification build, or
the workspace's own `.cargo/config.toml` `[env]`, which Cargo applies only to the build at hand, never to dependents),
so a published crate cannot impose it; it is not a Cargo feature, since unification would let any crate impose it.
`UnsafeCode::DISABLED` reads it with `option_env!` when `typekin-macro` itself compiles. rustc records the read in the
crate's dep-info and Cargo tracks it, so changing the variable rebuilds `typekin-macro` and re-expands every dependent
without a build script. `1`, `true`, `TRUE`, and `True` turn it on; unset, `0`, `false`, `FALSE`, and `False` leave it
off; any other value, the empty one included, fails the build of `typekin-macro` with a clear message. Never read the
variable during expansion (untracked on stable; `proc_macro::tracked_env` is nightly-only); `RUSTFLAGS --cfg` does not
reach proc macros under `--target`. When on, every typekin type of every crate in that build, dependencies included,
expands as `deny`, overriding the key
and the manifest (precedence: the variable, then the per-type key, then the manifest, then `allow`); it changes no
mode. A per-type `allow` under it is overridden, not an error (a deliberate exception to targeted diagnostics: a
switch that broke dependencies' builds would be unusable); requests that exist only with `unsafe`
(`storage = pattern`) stay errors as under `deny`, naming
`TYPEKIN_NO_UNSAFE` when it is the cause. Its cost covers dependencies too: narrow storage loses its enum (`Option`
may grow), packed fields validate at run time, and unchecked reads and arithmetic become checked. Nothing vouches
under it, so every `friend` is checked like a `mapped` type. Compile-time proofs stay the same: no declaration compiles
in only one of the two builds because of a vouch.
Development and certification builds then differ, so the disabled CI definition includes checks with it set. `typekin-facet` has no `unsafe`, and
`typekin-proof` only declares `vouched()`. A crate-root `#![forbid(unsafe_code)]` is invisible to the macro, so such a
crate uses the manifest table or the per-type key; changing `[lints]` changes rustc's arguments, so the crate
re-expands. The bitflag root forwards it to its value type, and on `text`, `packed`, and floats it decides only U8.

See [proof safety](proof-safety.md) for the permitted unsafe forms, the fully safe path and evidence requirements.
