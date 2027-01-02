---
type: domain
title: "Project boundaries"
description: "Start here for crate ownership, entry points and a worked text validation example."
sources:
  - resource: "typekin workspace manifests, facade exports, macro entry points and text constraint fixtures"
---
# Project boundaries

`typekin` is a Rust 2024 workspace around a procedural-macro crate. It generates newtypes, capability protocols, and
marker hierarchies. Types are transparent by default:

- `integral` and its fixed-overlay entry points `circular`, `delta`, `sequential`, `wrapping`, `point`, `nominal`,
  `counter`, `limit`, and `saturating`: integer newtypes, validation, conversions, math, and bitwise operations.
- `normalized_float`, `ieee_float` (and `point` on an `f32`/`f64` field), and `total_float`: float newtypes sharing the
  integral configuration. `ieee_float` preserves primitive equality and the sign of zero; `total_float` opts into
  [bitwise equality and total order](numeric-domains.md#float-membership-and-totality); `normalized_float` rejects NaN
  and stores `-0.0` as `+0.0`.
- `bitflag`: a unit enum plus a generated `{Enum}Value` type for combined or unknown bits; the value type's name is
  configurable.
- `packed`: a named-field struct as a transparent unsigned integer whose fields are typed bit windows
  (`#[bits(LO..HI)]`, `#[bit(N)]`), with a generated `{Type}Values` struct for `make` and `fields`.
- `text`: validated text newtypes over a `String`, `Box<str>`, `Arc<str>`, or `&'static str` (ADR 0031), using `std` or
  `alloc` paths as configured, with literal domains, declarative constraints (`len`, `chars`, `forbid`, `allow`,
  `case`), and `parsed = T`.
- `tree`: sealed branch traits and zero-sized marker leaves; trees can also be embedded in integral, bitflag, and text
  declarations.
- `friend`: capability protocols and a generated `of` constructor that calls the target's `of_parts`.

The public contract is the code generated for downstream crates. Treat compile-time diagnostics, generated trait
implementations, ownership, layout, constness, and runtime cost as API behavior.

## Workspace

`Cargo.toml` is a virtual workspace. All members inherit Rust 2024 and `rust-version` 1.101.0. Use the [command catalog](../commands.md) from the workspace root.

The repository is a Cargo workspace of three crates:

- `typekin/`: the crate users depend on (`no_std`). It re-exports every macro of `typekin-macro`, the module `v1` of
  `typekin-proof` as `typekin::proof`, and its macro `lit!`. Its own module `typekin::facet` holds the facet traits that generated types
  implement: `src/facet.rs` is written by hand, and `src/gen_*.rs` are [generated](sources.md#facet-generation).
  `typekin::prelude` holds the facet prelude and the traits `IntKin`, `FloatKin`, and `TextKin` (ADR 0041). Generated
  code reaches the proof crate through `typekin`, independently of the facet traits. `examples/` holds the runnable
  examples and their expansions; the crate's dev-dependency on itself turns on `facet_std` for them.
- `typekin-macro/`: the `typekin-macro` proc-macro crate and its tests. It has no build script: `machinery::lib` reads
  its feature `nightly`, which `typekin` forwards, and, with `option_env!`, the variables `TYPEKIN_UNSAFE`, which
  [overrules the `unsafe` overlays](../governance/configuration.md#unsafe-code-precedence) of a build, and
  [`TYPEKIN_TEST_FLAGS`](../governance/configuration.md#test-flags). -
  `typekin-proof/`: the compile-time proof crate every expansion depends on (ADR 0026; `no_std`, stable Rust,
  `#![deny(unsafe_code)]` except the three `vouched` declarations, versioned separately and slowly, so every typekin
  version in a graph shares its domain types and traits). Everything is in its public module `v1` (`src/v1/`, tests
  included); the root only declares it, and holds `lit!`, since Rust puts an exported macro there. `v1` has the domain
  types `IntDomain`, `FloatDomain`, and `TextDomain`
  with `IntForm` and `FloatForm`, the traits `IntKin`, `FloatKin`, and `TextKin`, and, in the `#[doc(hidden)]` module
  `internal`, which only expansions call, the engines (`int_within`: subset checks, table walks, budgets; `implied`: the
  same with floats; `text_within`: the same for text; `rescale`: the hull; `closure`: the enumeration of operations;
  `message`: refutation messages). The domain modules (`int`, `float`, `text`) import `vouch` and no engine.
  `typekin-macro` calls the same functions at expansion and in its unit sweeps, so each engine has one compiled source
  and no expansion carries engine text. Its vocabulary is the macro's too: `closure::Question` with `IntOp`, `Operand`
  and `OverflowPolicy` (what closure proofs ask), and `hot::Round`. `internal::hot` holds the only functions that
  generated code runs at runtime (`rescale` and `holds` of `Rescale`, `same` for text lists). `test_hot_slow` checks it
  against the functions rustc emits for a consumer (`fx_hot`): extend that consumer with a new kind of generated code.
  Evaluate every other proof call, domain accessors included, in a `const`.

The workspace root holds the shared manifest and lock file, the docs (`*.md`, `adr/`, `arena/`), `xscript/`, the
`justfile`, and `target/`, with the fixture crates in `target/typekin-fixtures/`. Fixture crates depend on `typekin/`
and carry an empty `[workspace]` table so they stay outside the workspace.

## Sources and outputs

- `PHILOSOPHY.md`: the project's design principles and intentional tradeoffs.
- `arena/`: investigations and reference material, not the public API contract. It is gitignored.
- See [macro sources](sources.md) for paths relative to `typekin-macro/` and the [domain index](index.md) for the relevant contract.
- For `typekin/examples/` and README see [documentation](../governance/documentation.md). For `xscript/`, CI and generators see [automation](../governance/automation.md).

## Example: a forbidden character appended to a String

For a change to `try_push`, read the [text contract](text.md) and use the [generated API recipe](../recipes/generated-api.md). In `typekin-macro/src/`, `lib.rs` routes `text` to `text/cfg.rs` and `text/maker.rs`. `text/methods.rs` supplies the edits of the facet `TextEdit` and the appends a type overrides (`machinery/facet/render/wrap.rs`). `TextMaker::checks_from` permits checking just the appended bytes only for private String storage with purely declarative constraints. Keep full validation for callbacks, parsed values and visible fields.

`ztests/e2e/fx_text_constraints.rs` declares `ToolId`. The test `push_reports_forbid` in `ztests/e2e/test_text_constraints.rs` compares appending `/` to `bin` with constructing `bin/`: both must report `Forbid` at byte offset 3. Use the [text check](../commands.md#focused-checks). A passing result covers the stable mode, not arbitrary callbacks or nightly const traits.
