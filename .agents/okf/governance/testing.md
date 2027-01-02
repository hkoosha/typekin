---
type: governance
title: "Validation"
description: "Select a test layer, organize fixtures and write behavior-focused assertions."
sources:
  - resource: "typekin workspace test layout, macro test targets and verification conventions; ADRs 0010 and 0039"
---
# Validation

Choose the smallest [check](../commands.md) that observes the behavior and affected callers. For a changed macro run a [relevant example](../commands.md#example-smoke-tests). For guidance changes validate the framework and walk affected routes. Report commands, results and missing coverage. A zero-match filter is not evidence.

## Where to test

All workspace crates use the same test layout. Declare unit tests under `#[cfg(test)] mod ztests;` in the crate root,
with `src/ztests/mod.rs` declaring `mod unit;` and `src/ztests/unit/mod.rs` registering the `t_*.rs` files. Integration
tests live under `src/ztests/e2e/` as a separate Cargo test target. In `typekin-proof` the module `v1` takes the place
of the crate root: its tests are in `src/v1/ztests/`. Do not add test files beside production modules.

Test behavior at the layer where it is observable:

- `src/ztests/e2e` is the default home for every test. A behavior a downstream crate can observe is tested there, as a
  consumer sees it, even when a parser or emitter test could reach it more directly: accepted configuration, defaults
  and flag resolution, construction, ownership, validation and domain membership, generated traits, methods, and their
  absence, constness, layout and storage, allocation, boundaries, and generated operations. Assert that a trait, method,
  or associated function is absent with `assert_not_impl!`, `assert_no_method!`, or `assert_no_associated_fn!`
  (`src/ztests/e2e/machinery/absent.rs`) in the fast modules; a violation fails to compile.
- `src/ztests/unit` holds only what the public surface cannot show: typekin's own diagnostics (a typekin rejection fails
  the consumer's build, and fixture crates are reserved for rustc's rejections), crate-private functions and data with
  no consumer-visible effect (closure-proof evaluation and its soundness sweeps, domain normalization, float query
  analysis), token details without a consumer-visible effect (attribute placement, item order, `#[inline]`), and pointer
  widths other than the host's. Before adding a test there, confirm that no consumer-side assertion can observe the
  behavior.
- Only what needs a separate crate goes into a fixture crate (`src/ztests/e2e/machinery/fixture.rs`): rejections only
  rustc reports (privacy, name resolution, bounds on private protocols, borrow checking, constant evaluation),
  crate-level attributes such as `#![no_std]`, other crates, toolchains, or targets. Add a case to an existing fixture
  before adding a fixture; compile-pass and rejection cases never share one.
- Test each behavior at one layer. Do not repeat in a fixture crate what a `src/ztests/unit` test or a fast-module
  assertion already covers.
- Tests never include or depend on `examples/`; examples are not tests. Declare test-specific types in `src/ztests/e2e`
  instead.
- For a change in what is [constant](../domains/constness.md), check the claimed calls on the `rust-version` toolchain,
  or with the `nightly` feature for nightly constness. For cross-mode proofs, put producer and consumer in the same
  dependency graph.

## Fixtures and modules

- Keep fixtures and tests in separate files. A `test_<name>.rs` holds only tests and their imports; everything they
  share lives in `fx_<name>.rs`: typekin declarations, helper types, functions, traits, constants, statics, and
  fixture-crate `Fixture`/`Case`/`Rejection` definitions. Fixture items are `pub(crate)` (or `pub` where the declaration
  under test needs it); validated value fields stay private, and a test that needs defining-module access gets a helper
  function in the fixture file. Items used by a single test stay in its body. The test file imports them with
  `use crate::fx_<name>::*;`.
- Machinery and fixtures are unconditional: they compile in every build. Gate one only when compiling it needs something
  the environment does not otherwise provide (a pointer width, a target, a Cargo feature, a binary required at compile
  time).
- Gate tests on modules, never on a `#[test]` function. Every inline test module in a `test_*.rs` file carries
  `#[cfg(test)]`. A test needing an extra condition moves into an inline module that adds it (`mod pointer_width_64`).
  Apart from its crate-level `#![…]` attributes and `extern crate alloc` (for `text(std = false)`),
  `src/ztests/e2e/main.rs` only declares modules and re-exports the machinery.
- Every test lives in an inline module of its `test_*.rs` file, even a module with a single test; no test function sits
  at the file's top level. Group tests with modules rather than separator comments: a section that would get a `// ----`
  heading is a module named after that heading. Prefer few modules; do not split a group that has no distinct subject.
- A test never passes by skipping. A missing toolchain, target, or tool fails the test.
- Changes to `absent.rs` or `fixture.rs` need a negative control showing the assertion fails when the asserted behavior
  is present.
- Keep fixture builds independent of ambient compiler flags and concurrent writes. Share builds within a run, not
  mutable output between independent runs. For rejection cases, verify that the harness rejects unrelated errors
  and errors attributed to the wrong case; see [fixture execution](../commands.md#fixture-crates-and-toolchains).

## Feature lanes

A Cargo feature counts for a whole build, so one test binary sees one combination. The tests run in two lanes, both with
`TYPEKIN_UNSAFE` and `TYPEKIN_TEST_FLAGS` empty ([precedence](configuration.md#unsafe-code-precedence)), so each type
decides about `unsafe` with its overlay:

1. no features: stable constness;
2. `nightly`.

- A test belongs in both lanes if its claim holds there; leave it ungated. One that needs the feature, or its absence, sits
  in a module with `#[cfg(all(test, feature = "nightly"))]` (or `not(feature = "nightly")`), and its fixture item in
  `fx_*.rs` carries the same `#[cfg(feature = ..)]`.
- A test of what the overlay `unsafe` permits uses a type that has the overlay. It needs no gate and runs in both lanes.
- Add no lane for the [test flag](configuration.md#test-flags) `unsafe__always_required`. The assembly, Miri and proof
  sweep fixtures set it (`ALWAYS_UNSAFE`) to get `unsafe` code from types without the overlay.
- A fixture crate chooses its features itself (`Fixture::features`), and `fixture_cargo` removes `TYPEKIN_UNSAFE` and
  `TYPEKIN_TEST_FLAGS` from its environment unless a case sets them, so its tests do not depend on the lane. Tests marked
  slow run once, in lane 1, so a slow test of the feature belongs in a fixture crate that sets it.
- A zero-match filter often means the wrong lane. Name the lanes that ran in the report.

## Fast and slow tests

- A test is slow when it takes 30 ms or more by itself, under the workspace's test profile and with nothing else
  running, or when it needs a fixture crate, whose build the first test of a run pays for. Every other test is fast.
- The name of a slow test's module ends in `slow`, so its path contains `slow::`. That is the only marker:
  `just test-fast` skips it and `just test-slow` selects it. `just test` runs both recipes.
- The `nightly` lane counts as slow as a whole: `just test-fast` builds and runs only the lane without features, and
  `just test-slow` also runs the unmarked tests with `nightly`.
- Doctests carry no marker. They run with the slow tests (`just test-slow`, or `just test-doc` alone), in both lanes and
  on stable. So `just test` runs them too, but not when it gets arguments that select tests.
- A `test_*.rs` file whose tests all build fixture crates is named `test_<name>_slow.rs`. Elsewhere a slow test goes into
  an inline module: `slow` inside the module whose helpers it uses, or `<name>_slow` when the whole module is slow.
- An unmarked test runs in the fast set, however long it takes. Measure a new test that sweeps or expands many inputs:
  `cargo +nightly test --locked -- -Zunstable-options --report-time --test-threads=1 <filter>`. Tests running beside it
  inflate the time several times over.

## Cases and boundaries

- Bugs should get a regression test that fails for the old behavior.
- Keep unrelated behavior in separate tests. A test's name and scope should identify the single behavior that can make
  it fail. This is not a single-assertion rule: use every assertion useful to verify the smallest helpful unit of
  behavior.
- A table-driven test is allowed when its rows vary in one way only: one kind of input changes, with the result that
  follows from it, and everything else is the same for every row, the operation under test included. For a math
  expression, `lhs` and `rhs` can be rows; the operator cannot, so another operator is another test. Sort the rows by
  input, name each row's values, and put them in every assertion message, so that a failure names its row. Prefer a
  table over several tests that restate one fact for other values. Whether to write a table is the decision of the
  test's author, human or agent; this rule decides only what a table may hold.
- A sweep that generates its inputs (every `u8`, each pair of operands, the prover's corpus) and compares each result
  with a reference checks one property. It is not a table, and may combine dimensions.
- Boundary tests matter: signed/unsigned conversion limits, ranges, invalid operation results, duplicate configuration,
  generic marker identity, ownership of non-`Copy` friends, and invariant-preserving text mutation.

## Test conventions

- Give each test a concise, behavior-focused name. Do not encode its complete input or generated case number in the
  name.
- Bind meaningful inputs to local variables rather than inlining them in the operation under test. Use the same variable
  in assertion debug messages.
- Format multiline fixture strings as ordinary Rust strings, without `\` line continuations. Lay out structured fixture
  content as it would appear in source code.
- Extract a fallible operation's result before asserting on it. For example, parser tests should use
  `let this = syn::parse_str::<Cfg>(it);` followed by `assert!(this.is_err(), "{it}");` or
  `assert!(this.is_ok(), "{it}");`; do not invoke the fallible operation directly inside `assert!`.
- Do not use `expect(input)` solely to assert success. Assert that the extracted result is `Ok`; if its value is needed
  afterward, assert first and then unwrap it.
- When checking an error, obtain it with `unwrap_err()` and assert its relevant properties. Do not pattern-match a
  `Result` solely to extract its error.

For compiler rejections see [fixture execution](../commands.md#fixture-crates-and-toolchains). For facet erasure and cost claims use [assembly verification](assembly.md).
