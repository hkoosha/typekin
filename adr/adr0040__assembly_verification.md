# ADR 0040: Assembly verification of zero cost

- Status: Accepted; the 2026-12-17 revision (coverage per expansion mode, float proof cases): Accepted (not yet
  implemented)
- Date: 2026-11-04 (revised 2026-12-15; 2026-12-17: the assembly matrix per expansion mode, float `Within` cases)
- Related: `typekin-macros/src/ztests/e2e/machinery/asm.rs` (`build`, `outlines`, `Build::assert_isolated`),
  `typekin-macros/src/ztests/e2e/machinery/asserts.rs` (`Expect`, `assert_ok`, `assert_not_longer`),
  `typekin-macros/src/ztests/e2e/machinery/ops.rs` (the probe pairs, `CLOSURE_CONTROL_OPERATIONS`),
  `typekin-macros/src/ztests/e2e/machinery/fixture.rs` (`fixture_cargo`), `typekin-macros/src/ztests/e2e/asm_case_*.rs`,
  `typekin-macros/src/ztests/e2e/test_*_asm.rs` (`test_partial_ord_asm.rs`), `typekin-macros/src/ztests/e2e/main.rs`,
  `PHILOSOPHY.md`, `AGENTS.md` (assembly rules); ADR 0002, ADR 0004, ADR 0005, ADR 0007, ADR 0010, ADR 0011, ADR 0012,
  ADR 0014, ADR 0016, ADR 0019, ADR 0026, ADR 0027, ADR 0029, ADR 0034, ADR 0038, ADR 0039, ADR 0041

## Context

Typekin promises that a wrapper vanishes: generated operations cost the same as hand-written code on the primitive. That
claim needs evidence that rustc and LLVM actually deliver it, at the opt-levels and on the targets consumers use.
"Compilation or `#[inline]` alone is not proof" (AGENTS.md, PHILOSOPHY.md).

## Decision

### Proof is assembly

- Each case (`asm_case_*.rs`) declares its own types and pairs of probes: `raw_*`, hand-written on the primitive, and
  `wrapped_*`, the typekin operation (`extern "C"` functions with matching signatures). A test compares the pairs symbol
  by symbol with `assert_ok(case, level, expect, operations)`.
- **Opt-levels 1, 2, 3 and s must match the raw code; opt-level 0 must differ** (negative control). `Expect::Match`:
  every pair is identical; `Expect::DiffEach`: every pair differs; `Expect::DiffAny`: at least one pair differs, for
  cases whose single inline layer can vanish even at level 0.
- **The O0 control is per fixture.** `#[inline(always)]` makes some pairs byte-identical even at O0 (see Evidence), so a
  global "O0 differs" assumption is false; each fixture shows its own difference at O0, otherwise the comparison has not
  shown it can detect anything. A case may also keep a control pair that must still differ when optimized (an unproven
  operation keeps its validation: `CLOSURE_CONTROL_OPERATIONS` in `machinery/ops.rs`, compared by
  `test_compile_time_asm.rs` on `asm_case_compile_time.rs`).
- **Some comparisons are not byte equality.** Below opt-level 2, checked float conversions compare against the same
  check behind one `#[inline(always)]` layer, which changes instruction selection by itself (ADR 0004); a packed
  record's `make`, whose values-struct argument schedules the same instructions differently from plain arguments,
  compares instruction counts (`assert_not_longer`: typekin's output is never longer; ADR 0029); and a facet operator
  (the facet modes, ADR 0038, ADR 0041) compares instruction counts where rustc's MIR inliner, which runs at
  opt-levels 2 and 3 only, leaves the facet crate's generic bodies to LLVM and the instruction selection differs from the
  raw code. Two more compare against hand-written code beside a byte-equal level: the text scan's `try_make` (ADR 0032)
  matches the hand-written check at 2 and 3, the same check behind `try_make`'s layers at 1 and s, and is not longer at
  z; the inline `Rescale` map (ADR 0027) matches hand-written arithmetic at 1, 2, and 3 and is not longer at s and z,
  where LLVM orders the same instructions differently. A facet case writes its raw probes in the facet crate's shape
  (`fail` with the message, a `match` on the validation), so every other pair stays byte-equal.
- **The erasure cases pin `unsafe_code = deny`,** as their probes are safe code; the `unsafe` forms and the storage that
  tells LLVM the domain have their own case and controls (`asm_case_storage.rs`; ADR 0011, ADR 0012).
- **What each case compares belongs to its feature:** closure proofs and literal macros (`compile_time`, ADR 0005, ADR
  0034), integer domains (`domain_int`, ADR 0002), error types (`error`, ADR 0007), floats (`my_f32`, `my_f64`,
  `my_unit`, ADR 0004), integers and their overlays (`my_u32`, `my_i32`, `my_sequence`, ADR 0014), the derived same-type
  comparisons (`my_u32`: `<`, `>=`, `cmp`; ADR 0019), `konst = nightly` arithmetic (`my_u64_const`, ADR 0010), packed
  (`packed`, ADR 0029), the facet crate (`facet_int`, `facet_kinds`, and its operators, friend protocols, and `PartialOrd`
  forwarded to `facet::Compare`, `facet_ops`; ADR 0038) and `Rescale` maps (`facet_int`, ADR 0027), saturation (`saturating`, ADR
  0016), `Step` under the `step` overlay (`step`, ADR 0014, ADR 0019), storage (`storage`, ADR 0012), bitflag operators
  under a `valid` callback (`flag_ops`, ADR 0028), the text character scan (`text_scan`, ADR 0032), `Within` (`within`,
  ADR 0026), and core's default float `ge` (`partial_ord`, ADR 0019).
- **A canary case pins a toolchain fact a decision rests on.** `partial_ord` holds no typekin type: it compares core's
  default `PartialOrd::ge` of a hand-written float wrapper (only `partial_cmp`) against the raw comparison and expects
  `Expect::DiffEach` on AArch64 and armv7 at opt-levels 1, s, and z (`test_partial_ord_asm.rs`). It fails when a
  toolchain folds that `ge`, which removes the reason ADR 0019 writes float `PartialOrd` methods out on those targets.
  Unlike an erasure case, its failure asks for a simplification, not a fix; its probes take `rhs` first so their bodies
  differ from `my_f32`'s and `my_f64`'s.

### Coverage per expansion mode (2026-12-17)

The facet crate becomes the default expansion (ADR 0041), so the matrix follows the modes:

- **Default mode** (facet, stable const): the full matrix. Every case above that does not pin a mode runs in it, and
  the facet crate cases (`asm_case_facet_*`) become the primary ones; opt-levels 1, 2, 3, and s must match, as before. ADR
  0038's recorded "not longer" comparisons stay where they are.
- **Inline** (`without = external`): today's inline cases, each pinning `without = external`, so the inline expansion keeps its
  erasure evidence.
- **Nightly mode** (`konst = nightly` with the facet crate): the existing `konst = nightly` case (`my_u64_const`) and the
  `facet_ops` cases under `konst = nightly`.
- **Float proofs** (ADR 0004): float `Within` cases from a source of the same primitive kind compare `of` against the
  bare raw value, and exact widenings (`f32 → f64`, integer → float) against the bare `as` cast, at opt-levels 1, 2, 3,
  and s, with opt-level 0 differing. Floats have no `Rescale`.

Moving the domain checks and the `Within`/`Rescale` engines into `typekin-proof` changes only constants evaluated at
compile time; the code under comparison is unchanged, which these cases confirm after the move.

### Targets and opt-levels

- Host checks link and run the fixture crate and read it with `nm` and `objdump`. The cross checks compile it as an
  object for `aarch64-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf` and `i686-unknown-linux-gnu` and read it with
  `llvm-nm`/`llvm-objdump` (`test_cross_asm.rs`).
- **Opt-level z** is compared too, in its own `opt_level_z` modules (cross: `aarch64_opt_level_z`) in the slow set. Size
  optimizations such as the AArch64 machine outliner move instruction sequences repeated anywhere in a crate,
  hand-written code included, into shared functions, which the erasure promise does not cover; the promise is opt-levels
  1, 2, 3 and s. With overflow checks on, a facet operator can also keep a call to core's `#[inline]` operator impl
  there (ADR 0038).
- The comparisons run in the slow set only (`#[cfg(feature = "default")]`, ADR 0039), kept apart from the compile-pass
  and rejection fixtures, and are not changed for unrelated work.

### Batching

- **One fixture crate per (target, opt-level), one module per case,** built once per run as
  `target/typekin-fixtures/asm_<target>_o<level>` (the first test builds it, concurrent tests wait). This is safe
  because the checked paths are `#[inline(always)]`: `alwaysinline` ignores caller count and cost, so how widely an
  `#[inline(always)]` helper is shared does not matter, and inline items are copied into every codegen unit that uses
  them, so the CGU split does not block inlining. Effects within one case (instruction selection below O2, the extra
  `#[inline(always)]` layer of checked float conversions) look the same batched or not. A non-inline callee shared
  across cases (core's `Option::expect` behind the facet crate's `fail`) can be specialized differently batched than alone,
  by constant propagation into the callee; that changes both probes of a raw/wrapped pair alike, so the comparisons
  hold, and the layout check reports it as known.
- **Cross-case merging is prevented in the source, not by flags.** LLVM can merge identical probes of different cases
  into an alias or a jump, so each case declares its own types and gives its probes distinct bodies (`my_u32_const`
  became `my_u64_const`, `my_sequence` uses `u16`/`i16`, five `my_unit` pairs take references). `Build::assert_isolated`
  fails a case whose probe shares an address with, or refers to, another case's code.
- **AArch64 at opt-level z builds one crate per case** (`outlines()`): the machine outliner, on by default there, would
  otherwise move sequences shared with other cases into shared functions, and probes with distinct IR can still compile
  to the same instructions.
- **Normalization.** Panic locations, anonymous constants and local labels are numbered across the whole crate, so the
  comparison renumbers them per crate; trailing `nop`/`int3` padding is dropped; crate names in generic paths become
  `crate::` (only at a segment start); functions are cut at their `nm --format=sysv` size (armv7 literal pools follow
  the code); relocated numbers are masked as `0x?` and relocations shown with `llvm-objdump --reloc` (i686 REL addends).
- **Fixture builds strip `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS` and `CARGO_BUILD_RUSTFLAGS`** (`fixture_cargo`). The
  `justfile`'s `-Zmacro-backtrace` moved const-panic diagnostics into `core/panic.rs` and broke three rejection tests,
  and "any other flag could change the code under comparison."

## Evidence

- At O0, `#[inline(always)]` made 6 of 9 float domain pairs byte-identical.
- Batching: the slow suite 121.6 s → 18.2 s (warm 3.5 s); cross targets 204.9 s → 24.3 s (warm 4.8 s). The per-test
  `/tmp` crates had grown to about 15 GB (197 × about 79 MB).
- Merging: a prototype found 16 merged groups across cases at every level ≥ O2; renaming probes alone did nothing,
  because merging works on bodies.
- Outlining: 36 probes differed batched against per-case at AArch64 z (21 outlined only when batched, 15 branching to
  differently numbered `OUTLINED_FUNCTION_*`).
- The batched-against-per-case equivalence check covered 269 probes, 4 targets and 6 levels; it was a throwaway.
  `xscript/asm_layout/check.py` reproduces it (the ignored e2e test `test_asm_layout`, through `compare_layouts`). On
  2026-12-11, with `rustc 1.102.0-nightly (e25a27c33 2026-12-10)`, it covered 382 probes, 4 targets and 6 levels (9168
  comparisons): AArch64 at z differed in 79 probes (the outliner), and `raw_facet_flags_retain` and
  `wrapped_facet_flags_retain` (`facet_kinds`) at opt-levels 1, s and z on the host, armv7 and i686 and at 1 and s on AArch64
  (22 differences, alike within the pair: the shared `Option::expect` above, whose message only `facet_kinds` alone passes
  to every call).
- On 2026-12-13, with `rustc 1.102.0-nightly (fb83c26bd 2026-12-12)` and the cases `flag_ops` and `text_scan` added, it
  covered 426 probes, 4 targets and 6 levels (10224 comparisons): no unexpected difference, 144 known (122 from the
  outliner at AArch64 z, the rest `facet_flags_retain`'s shared callee as above).
- The facet crate's operators against the inline expansion, per arithmetic and level at every opt-level: ADR 0038 (Evidence,
  "Operators and protocols"), including why the MIR inliner treats them differently.
- On 2026-12-15, with `rustc 1.102.0-nightly (995a63205 2026-12-14)`, a probe pair for a comparison with the primitive
  as a `Rel` friend without `external` (`MyU32 >= u32`, whose `PartialOrd<u32>` writes `ge` out as `Self::raw(*self) >= rhs`)
  was tried in `my_u32` and dropped. At opt-levels 2 and 3 on the host the wrapped probe compiled to
  `cmp %edi,%esi; setbe %al` where the raw `lhs >= rhs` compiled to `cmp %esi,%edi; setae %al`: the same instructions
  with the operands commuted, so not byte-equal. The pair also failed at 2 and 3 on AArch64 and at 3 on armv7 and i686,
  the levels the cross suites compare there (those diffs were not inspected), and matched at 1 and s. In the same builds
  the derived same-type `>=` (core's default through `partial_cmp`) and a friend `>=` forwarded to `facet::Compare`
  (`facet ops friend ge`, `facet_ops`) matched byte for byte at every level they are compared at. Writing a method out is
  therefore no guarantee of byte equality. The pair was dropped because it covered code the change that added the probes
  left alone; a probe of that shape would compare with `assert_not_longer`.

## Rejected alternatives

- **Trusting compilation or `#[inline]`.** Neither shows the optimizer removed the wrapper.
- **Three separate crates** (`typekin_perf_types` with the definitions, `typekin_perf_ok` at opt-level 3, "must match",
  and `typekin_perf_must_fail` unoptimized, "We expect the assembly to differ"), the first form from the user's prompts.
  Folded into one test crate in `a2c7f6c`, which became the `e2e` target.
- **One `[[bin]]` crate per test in a fresh `/tmp` directory** (the former "never batch" rule). Slow and disk-hungry
  (see Evidence).
- **`-Zmerge-functions=disabled`.** Forbidden by the user up front ("merging is not disabled with compiler flags"). No
  further reason was recorded.
- **`-Cllvm-args=-enable-machine-outliner=never`.** "A compiler flag that turns off a cross-function pass, close to the
  rule against disabling merging, and aarch64 at opt-level z would then no longer test the code consumers actually get."
- **Accepting outlining and normalizing outlined bodies.** "Batched still won't be identical to per-case."
- **Reverting batching.** Loses the measured speedup; per-case crates for AArch64 z alone ("Keep aarch64 per-case") keep
  it.
- **Opt-level z as opt-in.** The user made z opt-in: "-z is inherently at odds with promises of `type` vanishes … Even
  hand written code for plain numbers might be outlined too if pattern is repeated enough." Later the slow set was
  changed to include z again; no reason recorded. The quote stands as why z is outside the promise.
- **Dropping the `RUSTFLAGS` export from the `justfile`** instead of stripping it in fixture builds: not considered.

## Consequences

- Per-case types change coverage: `konst = nightly` arithmetic is tested on `u64`, not `u32`.
- `outlines()` stays; removing it after z became opt-in was offered and never answered. Outlined-function numbers are
  not normalized.
- Changed cases were never compared with the pre-batching builds.
- Proof of zero cost lives only in the slow set; the fast set has none (ADR 0039).
- A feature that claims erasure adds a case with its own types, distinct probe bodies, and its own O0 control.
