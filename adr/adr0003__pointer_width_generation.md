# ADR 0003: Pointer-width code generation

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-11)
- Related: `typekin-macros/src/zmachinery/zz_values.rs` (`Width`, `IntTy`, `N::at`, `bounds_for_pointer_width`,
  `can_safe_cast_to`, `by_width`, `by_width_grouped`, `pointer_width_cfg`), `typekin-macros/src/domain/int.rs`
  (`ResolvedDomain::per_width`, `per_width_condition`), `typekin-macros/src/integral/maker.rs` (`cast_targets`,
  `lossless`, `held`), `typekin-macros/src/integral/cast.rs`, `typekin-macros/src/integral/friend.rs` (per-width
  primitive `Make` friends), `typekin-macros/src/lib.rs` (cross-compilation example),
  `typekin-macros/src/ztests/unit/t_pointer_width.rs`, `typekin-macros/src/ztests/unit/t_domain_prover.rs`,
  `typekin-macros/src/ztests/e2e/test_pointer_width_compile.rs`,
  `typekin-macros/src/ztests/e2e/fx_pointer_width_compile.rs`; ADR 0002 (domain folding), ADR 0005 (proofs at every
  width), ADR 0012 (storage), ADR 0018 (conversions), ADR 0039 (test architecture)

## Context

`usize`/`isize` widths depend on the consumer's target, but a proc macro runs on the host. Code like
`N::USIZ => usize::BITS` inside the macro bakes in the host width: a 64-bit host building for wasm32 produced silently
truncating conversions and wrong domain checks.

## Decision

- Generate the applicable 16-, 32- and 64-bit variants in one expansion and put `#[cfg(target_pointer_width = "...")]`
  on the **generated items**. User: "all code paths are generated regardless of the target or host bit width."
  - Every analysis runs once per `Width` (`W16`, `W32`, `W64`) over the type's bounds at that width (`N::at` gives an
    `IntTy` with `bits`, `min`, `max`).
  - `by_width` emits one item without `cfg` when every width produces the same tokens, else one item per width;
    `by_width_grouped` and `pointer_width_cfg` give widths with equal results one `cfg(any(...))`. Width-independent
    items stay unconditional; items valid at no width are not emitted.
- This applies to accessors, conversion methods and traits, automatic primitive `Make` friends, domain validation, and
  every per-width constant (`MIN`, `MAX`, `FIRST`, published `Within` forms). Explicitly declared friends stay available
  at every width.
- Domains are folded and normalized per width (ADR 0002), so validation is emitted as one expression or a cfg-selected
  block (`per_width_condition`). The written endpoint tokens are preserved (`isize::MAX`, not its host value), and the
  unselected variants are not type-checked.
- Integer conversion losslessness is computed by range inclusion of source and destination at each width
  (`can_safe_cast_to`), narrowed by the bounds a private wrapper can hold (`held`, ADR 0018), not by hand tables.
  Checked (`try_into_*`) targets are the complement. Float bounds for `usize`/`isize` get one body per width.
- The public API varies by target by design: `u32 → isize` is `Into` on 64-bit, `TryInto<Error = ()>` on 16/32-bit.
- A fact typekin relies on must hold at every supported width, or the code that relies on it is emitted per width.
  Proofs (ADR 0005), the zero probe (ADR 0002), the `refine` subset check (ADR 0006) and `Within` (ADR 0026) require
  every width; enum and pattern storage need the same hull at every width or the wrapper keeps its other storage, and
  niche storage encodes per width where its code differs (ADR 0012).

``` rust
#[typekin::integral(konst = none)]
struct Wide(u64);

let value = Wide::make(1u64 << 32);
#[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
assert_eq!(value.try_into_usize(), Err(()));
#[cfg(target_pointer_width = "64")]
assert_eq!(value.into_usize(), (1u64 << 32) as usize);
```

## Evidence

- Observed before the fix (64-bit host → wasm32): `Wide(2^32).try_into_usize()` returned `Ok(0)`; automatic
  `Word::of(2^32u64)` produced raw `0`; const `usize` `byte4()` failed with E0080 (shift overflow); domain
  `[isize::MIN..-2_147_483_648, -isize::MAX..]` accepted `isize::MIN`.
- After (commit `abfef808`; historical, not rerun): native-64 and wasm32 runtime smoke, AVR 16-bit compile, 432
  width-specific conversion probes (12×12 pairs × 3 widths), downstream slow suite 461 passed.
- Proofs across widths (2026-12-11, `t_domain_prover`, ADR 0005): the closure prover takes the subject's `IntTy` per
  width (`closure::analyze`), so pointer-sized subjects are swept with three narrow stand-ins (4, 5, 6 bits: every
  interval in the fast set, every union of two in the slow set) and with the real 16-, 32- and 64-bit widths on sampled
  domains. A proof must hold at each width for every operand pair; no counterexample was found.

## Rejected alternatives

- **Host-sized constants or `#[cfg]` inside the proc macro.** The proc-macro crate is built for the host, so both select
  the host width.
- **Reading `CARGO_CFG_TARGET_POINTER_WIDTH` in the macro.** Cargo documents it for build scripts, not as a proc-macro
  target API.
- **Keeping symbolic ranges unmerged.** Sound, but per-width normalization was preferred "because range merging avoids
  runtime comparisons."
- **Hand-written lossless-cast tables.** They had an independent bug: `SAFE_I016_32` classed `i16 → u16` as safe, so
  `-1i16` converted to `65535`. Range inclusion derives the same answer from the bounds and cannot disagree with them.

## Consequences

- Expansions are larger (up to three cfg'd copies of an item).
- Code that compiles on one target may not have the same conversion traits on another.
- Unit tests pin per-width decisions (`t_pointer_width.rs`); the wasm32 fixtures need the nightly
  `wasm32-unknown-unknown` target, fail rather than skip without it, and run in the slow set (ADR 0039).
