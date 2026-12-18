# ADR 0039: Test architecture

- Status: Accepted (implemented); the 2026-12-17 revision (tests for published domains, expansion modes, and float
  proofs): Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-10; 2026-12-14: JSON diagnostic attribution, fixture root, lock seeding, nightly
  toolchain; 2026-12-17: domain, mode, and cross-mode tests, engines tested from `typekin-proof`)
- Related: `typekin-macros/src/ztests/e2e/main.rs`, `typekin-macros/src/ztests/e2e/` (`test_*.rs`, `fx_*.rs`),
  `typekin-macros/src/ztests/e2e/machinery/` (`absent.rs`, `fixture.rs`, `alloc.rs`, `asserts.rs`, `asm.rs`, `ops.rs`,
  `proc.rs`), `typekin-macros/src/ztests/unit/`, `typekin-macros/src/ztests/e2e/test_miri.rs`,
  `typekin-macros/Cargo.toml` (`[features] default`, `[[test]] e2e`), `.config/nextest.toml`, `justfile` (`test`,
  `test-fast`, `init`), `AGENTS.md` (Tests and verification); ADR 0011, ADR 0013, ADR 0026, ADR 0040, ADR 0041

## Context

Tests were spread across the root crate, per-test fixture crates and examples. Slow tests built a crate each, some
passed on any failure or by skipping, and failures did not say what broke. The public contract is what a downstream
crate sees, so most behavior is best tested as a consumer; but typekin's own diagnostics, crate-private analyses,
rustc's rejections, other targets and `unsafe` soundness each need a different layer.

## Decision

### Test at the layer where the behavior is observable

- **`src/ztests/e2e` is the default home.** It is the `e2e` integration-test target (`[[test]]` in
  `typekin-macros/Cargo.toml`, root `src/ztests/e2e/main.rs`) and uses typekin as a downstream crate does. A behavior a
  consumer can observe is tested there even when a parser or emitter test could reach it more directly: accepted
  configuration, defaults and flag resolution, construction, ownership, validation, generated traits and methods and
  their absence, constness, layout and storage, allocation (`machinery/alloc.rs`, `allocations_during`), boundaries, and
  generated operations.
- **Absence is asserted at compile time,** not with a crate: `assert_not_impl!`, `assert_no_method!` and
  `assert_no_associated_fn!` (`machinery/absent.rs`) fail to compile when the trait, method or associated function
  exists, in the fast modules.
- **`src/ztests/unit` holds only what the public surface cannot show:** typekin's own diagnostics (a typekin rejection
  fails the consumer's build), crate-private functions and data with no consumer-visible effect (closure-proof
  evaluation and its soundness sweeps, domain normalization, float query analysis), token details without a
  consumer-visible effect (attribute placement, item order, `#[inline]`), and pointer widths other than the host's.
  Before a test goes there, no consumer-side assertion can observe the behavior.
- **A fixture crate only for what needs a separate crate** (`machinery/fixture.rs`): rejections only rustc reports
  (privacy, name resolution, bounds on private protocols, borrow checking, constant evaluation), crate-level attributes
  such as `#![no_std]`, other crates, toolchains, or targets. A case goes into an existing fixture before a new fixture
  is added.
- **Each behavior at one layer.** A fixture crate does not repeat what a unit test or a fast-module assertion covers.
  Rejections reached through the same shared parser path are duplicates whatever their surface syntax; one
  representative stays.
- **Examples are not tests.** Tests never include or depend on `examples/`; test-specific types are declared in
  `src/ztests/e2e` (the generic `Mark<L: Lane>`/`Gap<L: Lane>` replaced `examples/my_tcp.rs` there).

### Fixture crates

- **Batched, one module per case.** A fixture crate holds many cases, each its own module, and is checked once
  (`check`), or built once (`build`) for errors only monomorphization reports, such as a generic target's `Within`
  proof. Compile-pass and rejection cases never share a crate.
- **A rejection matches its own message.** Fixture builds run with `--message-format=json`, and each error is attributed
  by its primary span (a span inside another crate's macro counts at the macro's outermost call site, as in rustc's
  human-readable output). A rejection passes only if rustc reports an error on a line of that case's module in the
  fixture package's `src/lib.rs` and every error there contains the expected text: the error's message followed by the
  labels of its primary spans, as rustc's short format shows them. Any other error, outside every case, in another file
  of the fixture, in a dependency, or without a span, fails every rejection of the fixture; only rustc's closing
  "aborting due to" summary is ignored. Reports list every error with its crate and position, and rustc's rendered
  diagnostics. Harness negative controls (`test_compile_fail.rs`, `mod harness`) show a case rejected as expected still
  failing next to an error outside every case or in another file.
- **Isolated builds.** Each fixture crate has its own directory and target directory under the fixture root,
  `target/typekin-fixtures/` unless `TYPEKIN_FIXTURE_ROOT` names another (so independent invocations need not share
  one), depends on `typekin/`, carries an empty `[workspace]` table to stay outside the workspace, builds with offline
  Cargo from cached dependencies, and some use stable. A fixture crate without a `Cargo.lock` starts from a copy of the
  workspace's, so it resolves the versions the workspace pins. Nightly builds use the toolchain `TYPEKIN_NIGHTLY`
  (`nightly` when unset; `nightly_toolchain`). Files are written only when changed, atomically through a temporary file
  renamed into place, and a crate shared by several fixtures (`literal_provider`) is written once per run. Fixture
  builds strip the caller's `RUSTFLAGS` (`fixture_cargo`; ADR 0040).
- **Miri** runs `cargo miri test --release` over the generated `unsafe` forms as its own fixture (`test_miri.rs`,
  `fixture::miri`) under the default `unsafe_code = allow`: U1, U2, U3, U5, U6 and U7. It needs the nightly `miri`
  component (ADR 0011).
- **Assembly fixtures stay separate** from the compile-pass and rejection crates and are not changed for unrelated work
  (ADR 0040).

### Fast and slow sets

- `typekin-macros` has one Cargo feature, `default = []`, which exists only as this switch. `src/ztests/e2e/main.rs`
  declares the fast modules unconditionally and the slow ones (fixture crates, assembly, Miri, `no_std`, pointer widths,
  other targets) under `#[cfg(feature = "default")]`. `cargo test --no-default-features` (`just test-fast`) runs the
  unit tests and the fast `e2e` modules; a plain `cargo test` runs everything, cross targets, wasm32 and opt-level z
  included.
- **Never pass by skipping.** A missing toolchain, target, component or tool fails the test. `just init` installs
  `expandem`, the four targets, and `llvm-tools`.
- **Machinery and fixtures are unconditional:** they compile in every build. One is gated only when compiling it needs
  something the environment does not otherwise provide (a pointer width, a target, a binary required at compile time).
- **Gate modules, never a `#[test]` function.** A test needing an extra condition moves into an inline module that adds
  it (`mod pointer_width_64`, `mod opt_level_z`). Apart from the slow-set `cfg`s, its crate-level `#![…]` attributes,
  and `extern crate alloc` (for `text(std = false)`), `main.rs` only declares modules and re-exports the machinery.
- **nextest is optional.** `just test` uses it when installed, else `cargo test`. `.config/nextest.toml` puts the
  fixture-crate tests in a `fixture-crates` group with `max-threads = 1`: nextest runs each test in its own process, so
  the `LazyLock`s that build a fixture crate once per `cargo test` run build it again per process, in shared
  directories.

### Published domains and expansion modes (2026-12-17)

The layer rules above decide where each of these lives; each is an individually named test:

- **Domain contents** (fast `e2e`, read through `<T as IntKin>::DOMAIN` and its kind's twins, ADR 0026), per kind and
  shape: hull, holes, `mul`, table, callbacks with their reason, a visible field, `refine`, a packed record's hull, a
  bitflag value, the extremes (ADR 0023); floats: intervals, NaN, zeros; text: values, length, chars, owner.
  `is_vouched()` under `unsafe_code = allow` and `deny`. Each in the default mode and under `without = external` where the
  output differs (ADR 0041).
- **Forgery shapes** (rejection fixtures): a hand-written type minting a vouched domain under `forbid(unsafe_code)`;
  `impl IntKin for Bar` whose `DOMAIN` is an `IntDomain<Foo>` (E0308); a float named as an integer source (`IntKin` not
  implemented).
- **Across modes**: a `without = external` target proving from a default-mode source and the reverse, in one crate.
- **Float proofs**: `Within` float → float within one primitive kind, the exact widenings (`f32 → f64`, integer → float,
  with the first inexact value as refutation), `typekin` float friends, and the targeted errors for float → integer and
  `f64 → f32` `Within`, `f64 → f32` friends, and float `Rescale`; refutations with their counterexamples (ADR 0004, ADR
  0027).
- **Inline**: a `no_std` fixture crate with `typekin = { default-features = false }` declaring every family under
  `without = external` with every proof capability compiles, and its expansion names no `typekin-facet` path; `external_path` beside
  `without = external` is a unit-tested rejection.
- **Engines once**: the unit sweeps (`t_domain_prover.rs`, `t_domain_closure.rs`, `t_domain_within.rs`) and their
  reference evaluators call the engines from `typekin-proof`, the code the generated constants call; float engines get
  exhaustive `f32` sweeps where feasible and sampled `f64` against a reference evaluator. The rendered-engines freshness
  test goes with the rendered copy.
- **Cross-version**: an `xscript/compat` lane with two typekin versions sharing one `typekin-proof`, where it can run
  offline; `just compat-mixed` mixes the three modes in one graph.
- **Constness per mode**: fast-module expectations follow the default mode's stable-const set and the nightly mode's
  const traits (ADR 0010, ADR 0041); fixtures that relied on the facet crate being opt-in name their mode explicitly.

### Layout and style

- **`test_<name>.rs` holds tests, `fx_<name>.rs` what they share:** typekin declarations, helper types, functions,
  traits, constants, statics, and the fixture-crate `Fixture`/`Case`/`Rejection` definitions. The test file imports them
  with `use crate::fx_<name>::*;`; items used by a single test stay in its body.
- **Visibility is not widened for tests.** Fixture items are `pub(crate)` (or `pub` where the declaration under test
  needs it); validated value fields stay private, and a test that needs defining-module access gets a helper function in
  the fixture file (`fx_lit.rs`'s `grade_by_path()` builds the private `Grade` inside its hidden module, ADR 0013).
- **Every test lives in an inline module** of its `test_*.rs` file, each with `#[cfg(test)]`, even a module with a
  single test. Groups are modules, not separator comments; few modules, none without a distinct subject.
- **No table-driven tests; one reason to fail per test.** Every case is an individually named `#[test]`, even when cases
  share setup or assertions; helpers are allowed, loops over a table of cases are not. A test's name and scope identify
  the single behavior that can make it fail. This is not a single-assertion rule.
- **Fixture unification merges only semantically identical fixtures.** Look-alikes stay where type identity or separate
  compilation is the point: `My32` beside the assembly case's types, `RootBeforeNested`/`NestedBeforeRoot`, friendship's
  `DefaultSource`/`CheckedSource`, `konst = nightly` beside default types.
- **Negative controls for the machinery.** A change to `absent.rs` or `fixture.rs` comes with a negative control showing
  the assertion fails when the asserted behavior is present.
- **Conventions.** Concise, behavior-focused test names without the full input or a case number; meaningful inputs bound
  to variables and reused in assertion messages; a fallible operation's result extracted before asserting on it
  (`let this = syn::parse_str::<Cfg>(it); assert!(this.is_err(), "{it}");`), an error obtained with `unwrap_err()`, and
  no `expect(input)` used only to assert success. A bug gets a regression test that fails for the old behavior. Boundary
  tests matter: conversion limits, ranges, invalid operation results, duplicate configuration, generic marker identity,
  ownership of non-`Copy` friends, invariant-preserving text mutation.

## Evidence

- Absence assertions as macros turned about 45 slow tests (a crate each) into fast ones.
- Batching the remaining fixtures into shared crates: about 42 s → 8.6 s.
- Tightening the rejection check: 18 tests passed on any build failure; the tightened check immediately caught an extra
  non-const error in a new fixture.
- nextest as the runner: about 90 s against about 10 s with `cargo test`, because each process repeats the `LazyLock`
  fixture builds.
- The fixture crates use about 407 MB of target directories.

## Rejected alternatives

- **A separate crate for "type lacks method/impl".** First believed impossible without one; then found expressible at
  compile time (`absent.rs`).
- **Rejection tests that accept any build failure.** They passed on unrelated errors (see Evidence).
- **Early return when wasm32 is missing.** It hid broken fixtures (private tuple construction in a hidden module,
  non-const calls in `const` items).
- **A Cargo feature per environment requirement** (each cross target, wasm32, opt-level z, and an umbrella slow
  feature). The first design, replaced by the one `default` gate. Keeping cross targets outside the slow set (a slow run
  once failed with "can't find crate for `std`" for want of a rustup target) went with it: `just init` installs every
  target, and a missing one fails the run, as any missing tool does.
- **Gating fixtures on features.** "Compilation of test fixtures is quite fast"; gate only where enabling would need
  something the environment lacks.
- **Every condition in the crate root.** The user wanted the root "attribute free"; it keeps only the slow-set gate on
  module declarations, and every other condition sits on an inline module in its test file.
- **Widening visibility for tests.** `Grade` was made `pub(crate)` and reverted: the test must exercise a private type,
  so it goes through `grade_by_path()`.
- **Table-driven tests for a shared contract.** User: "they HAVE to be individual tests, ALWAYS". Titles must say what
  broke.
- **nextest as the required runner.** About nine times slower here (see Evidence); a test group per fixture crate to
  regain parallelism was not done.
- **One shared fixture build directory.** Less disk, but builds would queue; never answered, so the per-crate
  directories stay.
- **Mixing assembly checks with other fixtures.** User: "They are just too important" (ADR 0040).
- **Tests that use `examples/`.** Examples are not tests; `my_tcp` was replaced by test-only types.

## Consequences

- The fast set (`--no-default-features`) proves no zero cost: the tests that compare code, such as a proven division, a
  proven `core_math` method, and an unproven `+` keeping its validation (`asm_case_compile_time.rs`), run only in the
  slow set (ADR 0040).
- A plain `cargo test` needs nightly, the four extra targets, `llvm-tools`, `nm`/`objdump`, the `miri` component, and
  cached dependencies for offline fixture builds; without them it fails rather than skips.
- `just test` also runs the Markdown and Rust formatters first.
- Fixtures cost disk under the fixture root (see Evidence).
