---
type: guidance
title: "Command catalog"
description: "Select a focused typekin check and distinguish verification from regeneration."
sources:
  - resource: "typekin manifests, root justfile, xscript, test registrations and skillator launcher"
---
# Command catalog

## Focused checks

Run project commands from the workspace root. Use rustup with the named toolchain, Cargo and locked dependencies. Cargo writes build output under `target/`, can fetch dependencies, and runs build scripts and macros. These checks do not regenerate tracked files. Commands describe available checks, not recorded passes.

| Scope | Invocation | Coverage and prerequisites |
| --- | --- | --- |
| [Text append rejection](domains/project.md#example-a-forbidden-character-appended-to-a-string) | `cargo +nightly test --locked -p typekin-macro --no-default-features --test e2e -- test_text_constraints::appending::push_reports_forbid test_text_constraints::appending_facet::push_reports_forbid --exact` | Expect two tests: inline and default facet. The macro crate's dev dependency enables `facet_std` and `facet_serde`. |
| Macro analysis or diagnostics | `cargo +nightly test --locked -p typekin-macro --lib -- t_domain_prover::` | Proof sweeps; replace the filter with the affected unit module, e.g. `t_facet_gen::` for facet freshness. |
| Downstream behavior | `cargo +nightly test --locked -p typekin-macro --no-default-features --test e2e -- test_text_constraints::` | Substitute the affected module. Disabling the macro package's default feature omits slow modules, not the facade's facet dependency. Check actual test counts. |
| Static checks | `just check-fmt` or the workspace Clippy command below | Nightly rustfmt or Clippy respectively. `just clippy` is not the all-target warnings-as-errors check. |

## Workspace commands

Use these commands from the repository root:

```sh
cargo +nightly fmt -- --check
cargo +nightly clippy --locked --workspace --all-targets -- -D warnings
cargo +nightly test --locked --no-default-features
cargo +nightly test --locked
cargo +stable run --locked --example my_text
cargo +1.101.0 check --locked -p typekin-proof
```

## Example smoke tests

Run a relevant example as a smoke test for the changed macro. On stable, `my_u32_non_const` exercises `konst = none`,
while `my_u32_stable_const`, `my_tcp`, `my_text`, `my_flag`, `my_f64`, `my_unit`, `my_f32_point`, `my_packed`,
`my_within`, and `my_facet_yes` exercise the default mode, and `my_facet_no` the inline mode (`without = external`); the
nightly-mode example (`konst = nightly`) runs on nightly. Nightly const settings and other unstable features require the
corresponding feature gates.

## Lanes and probes

Use `just` and Bash from the root. `TYPEKIN_NIGHTLY` selects the nightly for test recipes and nested builds. See `justfile` for toolchain and target setup; `just init` installs tools and targets, not a check.

- `just test-fast` runs format, Clippy, unit tests and fast downstream modules. `just test` adds slow modules. `just test-baseline` uses the dated nightly from `justfile`. Run only the lanes needed.
- `just msrv` checks downstream MSRV consumers. `just compat-mixed` exercises modes together. `just compat-latest-deps` resolves newer dependencies in a copy and may need network access.
- For a declaration, a scratch snippet, an LLVM probe or a before/after comparison use [generated code inspection](recipes/inspect-generated.md). Snippet tools require Python 3.
- `python3 xscript/float_cmp_bench.py` compares NaN-free `ieee_float` ordering with equality followed by `total_cmp` on
  the host. Add `--asm --levels 3` for the four assembly targets instead. Both use the offline scratch crate tools.
- `python3 xscript/benchmarks/proof_forms/bench.py` compares the compile time of `Within` and `Rescale` proofs across
  revisions. Its `README.md` holds the cases and results. A full run takes minutes: narrow it with `--revs`, `--cases`.
- `python3 xscript/hot_same/inline.py` and `xscript/hot_map/inline.py` measure what inlining `hot::same` and
  `hot::rescale` of `typekin-proof` is worth, `xscript/hot_same/bench.py` ways to compare texts, and
  `xscript/hot_map_exact/bench.py` `hot::rescale` against the same calculation in `u128`. The `README.md` beside each holds the results: measure again when changing the
  function.
- Run the affected slow module instead of the whole suite: `just test-fixtures`
  (compile-fail and compile-pass cases, which proof functions run at runtime (`test_hot`), `no_std`, pointer widths, vendored `quote`; tens of seconds warm),
  `just test-asm` (every assembly comparison), `just test-miri` (Miri and the operator sweep). Each accepts additional
  test-name filters. A fixture crate holds all its cases, so one case cannot be built alone. Rustc-only
  diagnostics surface here, not in the fast set.

## Fixture crates and toolchains

The `e2e` target requires nightly. `--no-default-features` runs the unit tests and the fast `e2e` modules; a plain
`cargo test` adds the fixture crates, the host assembly comparisons (opt-level z included), and the other targets. A
fixture crate holds many cases, one module each, and is checked once (`check`), or built once (`compile`) for errors
only monomorphization reports, such as a generic target's `Within` proof of a friend that names its parameters; a
rejection must report its expected error inside its own case module, and every error there must match it; errors are
read from Cargo's JSON diagnostics by primary span, and an error outside every case (another file, a dependency) fails
every rejection of the fixture. Fixture crates and their target directories live in `target/typekin-fixtures/`, or under
`TYPEKIN_FIXTURE_ROOT` to isolate an independent run; each starts from the workspace's `Cargo.lock`, uses offline Cargo,
and requires cached dependencies, and some use stable. Nested nightly commands use `TYPEKIN_NIGHTLY` (default
`nightly`). The 32-bit pointer-width fixtures require the nightly `wasm32-unknown-unknown` target; they fail rather than
skip when the target is missing. The Miri fixture (`src/ztests/e2e/test_miri.rs`, `fixture::miri`) runs
`cargo miri test --release` over the `unsafe` forms and requires the nightly `miri` component.

Assembly cases
(`asm_case_*.rs`) are the modules of one fixture crate per target and opt-level (AArch64 at opt-level z: one per case),
built once per test run; each test compares its own case's probes symbol by symbol. Host checks run that crate and
require `nm` and `objdump`; the cross checks compile it as an object for `aarch64-unknown-linux-gnu`,
`armv7-unknown-linux-gnueabihf`, and `i686-unknown-linux-gnu` (nightly targets) and read it with
`llvm-nm`/`llvm-objdump`.

`just init` installs `expandem`, the `rust-version` toolchain, and the latest and the pinned
nightly (`baseline` in the `justfile`) with the four targets, `llvm-tools`, and `miri`, and fails when `nm` or `objdump`
is missing.

See [assembly verification](governance/assembly.md) for level-specific requirements.

## Command effects

`just test`, `just test-fast`, `just test-nextest`, `just test-baseline` (every command on the pinned nightly),
`just test-fixtures`, `just test-asm`, `just test-miri`, `just check-fmt`, `just build`, `just clippy`, `just msrv`,
`just compat-mixed`, and `just compat-latest-deps` rewrite nothing; `just expand-one` and `just asm-probe` write only
under `target/typekin-scratch/`.

## Commands that rewrite files

- `just facet-gen` renders and checks in a disposable copy before updating changed `typekin-facet/src/zz_gen_*.rs`. Use only when the defining inputs change.
- `just expand [NAME]` regenerates the example expansions with `expandem --daemon` and nightly formatting. It is the preferred way to [expand](governance/documentation.md#examples-and-expansions).
- `just fmt` formats Rust and Markdown, including `arena/` via `just fmt-arena`. Both `just fmt` and `just fmt-markdown`
  format the root and `adr/`, including README: do not run them unless that README change is explicitly requested.
- `just fmt-rust`, `just fix`, `just fix-all` and `just expand` rewrite Rust sources only.

The root `justfile` does not export `RUSTFLAGS`; `xscript/facet_gen.sh`, the
snippet tools, and fixture builds strip the caller's rustc flags anyway, so nightly-only flags never reach their stable
commands.

## Framework checks

These commands check the agent framework, not the host project's Rust code. From `.agents/`, run `./skillator.sh` or `./skillator.sh --ekran` for full validation. The launcher builds the local `skillator` executable when it is missing or older than the script. Cached invocations need neither Cargo nor network access.

Pass `--root DIR` or `--root=DIR` once, anywhere before or after the command. Paths are relative to the caller. For example, `./skillator.sh --root okf review` and `./skillator.sh review --root=okf` are equivalent. Without a root the script selects the appropriate directory beside itself. Direct executable invocations default to the current directory. Validation always uses the executable beside the launcher, never one from a validation target.

| Purpose | Command | Root and coverage |
| --- | --- | --- |
| Check the complete installation | `./skillator.sh` | Host directory containing both trees; runs all three checks |
| Check standalone OKF | `./skillator.sh validate-okf` | Bundle directory; YAML mappings and reserved files |
| Review knowledge | `./skillator.sh review` | Concept ID, status, derived trust, freshness, and replacement |
| Check native Agent Skills | `./skillator.sh validate-skills` | Skills directory; native layout and metadata |
| Lint this framework | `./skillator.sh lint-framework` | Navigation, local targets, routing, and skill agreement |

### Local release build

Run `./skillator.sh --optimize` to force a fresh build without running validation. The default output is `.agents/skillator`; `--root` selects a different existing output directory for this command only. Nothing is installed globally.

Building requires Rust 1.88 or newer, Cargo, and a native linker. The script writes its embedded Rust source, manifest and lockfile into a `mktemp -d` workspace and runs `cargo build --locked --release`. Cargo may download missing crates into its normal cache. The script cleans up the workspace and atomically replaces the executable only after a successful build.

The release profile uses fat LTO, a single code generation unit and the build CPU's instruction set. The binary is Git-ignored. Rebuild on each target machine.

Use the [maintenance guide](maintenance.md) to interpret trust and freshness. Passing a structural check is not verification of a claim.
