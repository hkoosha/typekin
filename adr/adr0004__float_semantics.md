# ADR 0004: Float semantics

- Status: Accepted (implemented); the 2026-12-17 revision (published float domains, float proofs): Accepted (not yet
  implemented)
- Date: 2026-11-04 (revised 2026-12-10; 2026-12-17: float wrappers publish a `FloatDomain` through `FloatKin`, the
  extremes move into it, float `Within`/`typekin` friend proofs: same kind, and exact widenings from `f32` and integers;
  floats accept `unsafe_code`)
- Related: `typekin-macros/src/domain/float.rs` (`MathProvider`, `admits_nan_untyped`, `check_divisor`, `query`,
  `neg_closed`), `typekin-macros/src/integral/float.rs` (`make_core_float`, `decided_query`, `make_iterator_folds`),
  `typekin-macros/src/integral/impls.rs` (`Ord`, `Hash`), `typekin-macros/src/integral/items.rs` (`float_cmp`),
  `typekin-macros/src/integral/cast.rs` (float conversions), `typekin-macros/src/integral/cfg.rs`
  (`apply_float_defaults`, `apply_float_totality`, `require_private_totality`, `check_kind_settings`, `settle_nightly`),
  `typekin-macros/src/integral/flags.rs` (`TOTALITY_FLAGS`), `typekin-macros/src/integral/overlay.rs`
  (`OverlaySpec::float`, `Overlay::accepts_float`), `typekin-macros/src/integral/friend.rs`
  (`reject_lossy_float_relations`), `typekin-macros/src/zmachinery/zz_forward.rs` (`CORE_FLOAT`, `FLOAT_MATH`,
  `Gate::Unordered`), `typekin-macros/src/ztests/unit/t_float.rs`, `typekin-macros/src/ztests/e2e/test_float.rs`,
  `typekin-macros/src/ztests/e2e/test_float_asm.rs`, `typekin-macros/src/ztests/e2e/asm_case_my_i32.rs`,
  `xscript/select_asm/count.py`, `xscript/macro_cost_bench/bench.py`, PHILOSOPHY.md; ADR 0002 (domain language), ADR
  0005 (proofs), ADR 0008 (`checked`), ADR 0009 (rustc's checks), ADR 0010 (constness, `with = nightly`), ADR 0011
  (unsafe code), ADR 0014 (overlays), ADR 0018 (conversions), ADR 0019 (trait impls), ADR 0023 (extremes), ADR 0024
  (friendship), ADR 0025 (`typekin` friends), ADR 0026 (published domains, `Within`), ADR 0027 (`Rescale`), ADR 0041
  (expansion modes)

## Context

Float newtypes (`#[typekin::float]`, `point` over a float) reuse the integral generator, but `f32`/`f64` have NaN, two
zeros, infinities and rounding. Each integral habit (`Ord` via `unwrap`, `as` round trips, bit operations, `NonZero`,
closure proofs) has to be checked against IEEE semantics and zero-cost assembly. This ADR records those per-feature
decisions.

## Decision

### Float domains

- Floats use the domain grammar of ADR 0002 with float constants (`fNN::MAX`, `fNN::INFINITY`, `fNN::consts::PI`,
  emitted through `::core`); `fNN::NAN` is not a constant, and `{f64::NAN}` is an error
  (`NaN never compares equal; use is_nan or !is_nan`). A literal that overflows to infinity or a non-zero literal that
  underflows to zero is an error (`1e-400 underflows f64 to zero; write 0.0 or a larger magnitude`).
- A domain that admits every value or none, NaN included, is an error. Where it tests only the value itself, a
  representative of every stretch between its breakpoints decides it (`..f64::NEG_INFINITY` admits no value); otherwise
  the normalized tree does.
- Ranges, rosters and multiples never hold NaN; complement is taken within the type, so `!{0.5}` admits NaN. There is no
  `>`: `0.0.. & !{0.0}` reads "positive" and compiles to the single comparison `> 0.0`.
- Whether a domain admits NaN is decided at parse time, independent of `f32`/`f64` (`admits_nan_untyped`, both NaN signs
  probed): every whitelisted function maps NaN to NaN. A domain that rejects NaN makes the type **NaN-free**. A domain
  that admits NaN gets the hint `it admits NaN; write (domain) & !is_nan`.
- Float divisors (`mul`, `rem_euclid`, `div_euclid`) must be finite, positive, and exactly the written decimal:
  `mul(0.1)` is an error (`0.1 is not exactly representable as f64 (it is …); use a divisor such as 0.125`).
- Domain functions: the stable `core` predicates (`is_nan`, `is_finite`, `is_infinite`, `is_normal`, `is_subnormal`,
  `is_sign_positive`, `is_sign_negative`) and lenses (`abs`, `signum`, `copysign(c)`, `recip`, `to_degrees`,
  `to_radians`); the rounding family, `fract`, `mul_add`, `sqrt`, `cbrt`, `rem_euclid` and `div_euclid` need a math
  provider. `powi` is rejected (its rounding depends on the optimizer), and so are transcendentals.

### The published float domain and float proofs (2026-12-17)

- Every float wrapper (`float`, `point` over a float), in every expansion mode (ADR 0041), implements
  `typekin::proof::FloatKin` with `const DOMAIN: FloatDomain<Self>` (ADR 0026), built from `ResolvedFloatDomain`: the
  kind (`f32`/`f64`); a `FloatForm` of sorted disjoint intervals `(lo, lo_inclusive, hi, hi_inclusive)` as bit patterns
  of the kind (exact, no rounding), or the reason there is none (a function lens, `mul`, `valid` callbacks); whether
  NaN, `-0.0`, and `+0.0` are admitted (`admits_nan()`, `admits_neg_zero()`, `admits_pos_zero()`); the extremes and text
  (ADR 0023: the next representable value at an exclusive bound, infinities at open ends, `+0.0` over `-0.0`, never
  NaN); the literal macro's declaration hash (ADR 0034); vouched under `unsafe_code = allow` (U8, ADR 0011). The domain
  is the API domain, as for integers.
- Float proofs read it (`<Src as ::typekin::proof::FloatKin>::DOMAIN`) through engines in `typekin-proof`, whose float
  arithmetic and comparison in `const fn` are stable since Rust 1.82, below the `rust-version`:
  - **F1, float → float `Within`, same primitive kind** (`f32` into `f32`, `f64` into `f64`; the bits move, no
    conversion): the source's form is a subset of the target's accepted form: every interval contained (exact
    bit-pattern ends), NaN admitted only if the target admits it, each zero only if admitted. The target's form is
    decided at expansion; lenses and `mul` without an exact form are opaque, with a reason.
  - **F2, exact widenings.** `f32 → f64`: every `f32` (±0, ±inf, and NaN included) is exactly an `f64`, so the source's
    `FloatForm` is widened exactly and checked as in F1. Integer → float where every value the source can hold is
    exactly representable: |v| ≤ 2^24 (`f32`) or 2^53 (`f64`), or larger values provably multiples of a sufficient power
    of two from the integer form's residues. Decided at expansion for primitives (`u8`/`i8`/`u16`/ `i16` into `f32`, up
    to `u32`/`i32` into `f64`), from the published `IntDomain` form for wrappers; a refutation names the first inexact
    value. Engines `within::float_from_float` (same kind and `f32 → f64`) and `within::float_from_int`.
  - **F3, float → integer `Within`:** rejected, a targeted error at the capability.
  - `f64 → f32` `Within` or `typekin` friends and float `Rescale` (ADR 0027) are targeted errors: typekin computes a
    float only where the conversion is exact, and a narrowing or a linear map rounds.
  - **F5, `typekin` friends with floats** from the same primitive kind, from `f32` into `f64`, or from an integer source
    F2 accepts skip implied conjuncts by `FloatDomain` subset, F1's and F2's engines (ADR 0025). Packed float fields
    stay an error (ADR 0029).
- Floats keep rejecting `Bit` and the integer-only flags; closure proofs stay integer-only (Non-goals).

### The math provider

- `math = core | std` (float only; on an integer it is an error:
  `math selects the float math provider; integer domain functions are always available`) selects where functions beyond
  stable `core` come from, for domains and for the `float_math` API. `core`, the default, has none: `float_math` is off
  and such a lens is an error (`floor needs math = std (std) or with = nightly (no_std, nightly core_float_math)`).
  `std` calls the inherent methods.
- `with = nightly` (ADR 0010) selects `::core::fNN::math` instead (no_std, `#![feature(core_float_math)]`; internally
  `MathProvider::Nightly`, which `math` names no row of) and turns `float_math` on unless `without = float_math`. `math`
  beside it is an error at `math` (`` `with = nightly` reads float math from `::core::fNN::math`; remove `math` ``).
- The `float_math` forwards follow the provider by default; the transcendentals (`exp`, `ln`, `sin`, `powf`, …) exist
  under `std` only. The `checked` overlay leaves `float_math` out, since its functions return `Self` from results they
  would have to panic on (ADR 0008). Which of them are `const` is ADR 0010's.

### Totality

- `Eq`, `Ord` and `Hash` exist only when the type is NaN-free *and* its value field is private (a visible field lets
  code outside store NaN). Requesting them otherwise is an error, not a silent skip
  (`{name} requires a NaN-free float type; {hint}`, `{name} on a float type requires a private value field`).
  PHILOSOPHY: "a diagnostic, not a silently weaker `Ord` that panics or lies".
- A NaN-free float rejects NaN in every build (typekin's validation always runs, ADR 0009), so `Eq`, `Ord` and `Hash`
  stay sound.
- `Ord::cmp` is branchy, `if l < r {Less} else if l > r {Greater} else {Equal}` (`float_cmp`): 7/4/10 instructions
  (x86_64/aarch64/armv7, O3), no panic path, so it is `const` wherever the `Ord` impl is. Integers keep
  `partial_cmp().unwrap()`. `PartialOrd`'s explicit `lt`/`le`/`gt`/`ge` are ADR 0019's.
- `Hash` hashes `to_bits()`, of `raw + 0.0` where the domain admits both zeros, so `-0.0` and `+0.0` hash alike (4
  instructions, x86_64/aarch64); the `+ 0.0` is left out when the domain admits at most one zero.
- `raw()` carries no assume hints (`assert_unchecked` and the like). Floats accept `unsafe_code = allow | deny` (default
  from the crate's manifest, ADR 0011), which decides only whether the type vouches for its published `FloatDomain` (U8,
  ADR 0026), as for `text` and `packed`: that is the only generated `unsafe` in float output; an assume form waits for a
  measured gain.
- `min`, `max` and `clamp` are forwarded only to types without `Ord` (`Gate::Unordered`). Each returns one of its
  operands, except a NaN, whose sign `core` leaves open (`min`/`max` of two NaNs, `clamp` of one), so they validate
  their result only where a NaN passes the domain with one sign only, or passes it beside `valid` callbacks
  (`Structural::Select`); otherwise `min` and `max` also exist under `checked`. An `Ord` type uses `Ord`'s, which select
  valid values without validation. `Ord::max(+0.0, -0.0)` follows `cmp` (equal → the second argument), not IEEE `max`.

### Queries and constants

- `core_float` queries (`is_nan`, `is_normal`, …) depend only on sign × `FpCategory` (10 classes). Where every class the
  domain may admit answers alike, the forward returns a constant with a doc line
  (`` Always `false`: no value in the type's domain is NaN. ``). Exact for NaN/±inf/±0, conservative for
  subnormal/normal. Only with a private field: `ExposedUnit(f64::NAN).is_nan()` stays `true`. `valid` callbacks do not
  block it, since they only narrow. `classify()` is not folded.
- No primitive constant is forwarded. `Self`-typed ones (`NAN`, `EPSILON`, `PI`, the primitive's `MAX`) could be
  invalid; typekin's extremes are the published domain's `min()`/`max()` (ADR 0023). The format metadata (`RADIX`,
  `MANTISSA_DIGITS`, `DIGITS`, `MIN_EXP`, `MAX_EXP`, `MIN_10_EXP`, `MAX_10_EXP`) was forwarded until 2026-12-12 and
  dropped: the primitive's own constant (`f64::MANTISSA_DIGITS`) says the same.

### Arithmetic and folds

- rustc's float arithmetic never panics, so a float operation has no rustc check to leave to rustc (ADR 0009); typekin's
  validation of the result is its only check. Float `clamp`'s out-of-order bounds panic in `core` with no typekin test
  first.
- `Neg` and `abs` skip validation where the domain is symmetric or `abs` maps it into itself (structural proofs, ADR
  0005); there are no float closure proofs. Proofs over other types' floats are `Within` and `typekin` friends from the
  same primitive kind or an exact widening (the published float domain above).
- `Sum`/`Product` (on by default, off under `point`) fold the raw values as `core` does (from `-0.0` and `1.0`) and
  validate the result once. An empty sum is `-0.0`, so it panics when the domain excludes `-0.0`. Under the `checked`
  overlay they are impls on the operators' `Result` (ADR 0008).

### Conversions

- `f64 → f32` narrowing keeps NaN and ±inf: `t as f64 == r || r.is_nan()`; a finite value must round-trip.
- Float → integer `try_into_*`: the `as` round trip alone when the target's `MAX` is exact in the float (a saturated
  result only equals `r` when `r` is `MIN` or `MAX` itself); otherwise the round trip plus `r < 2^bits` (`2^(bits-1)`
  signed), with bounds emitted as exact decimal literals (`f32::INFINITY` for `2^128`), per pointer width for
  `usize`/`isize`. It rejects rounding, NaN, ±inf and out-of-range values; `-0.0` converts.
- Integer → float: `into_*` where every value the wrapper can hold is exact (`2^mantissa_digits` bounds the held
  magnitude, ADR 0018), otherwise `try_into_*` with the round trip plus `t < 2^bits`, because `MAX` can round up to
  `2^bits` and saturate back.
- Primitive friends without a written conversion: `Make` friends convert with `as` and may round; `Rel` and `Math`
  primitive friends must convert exactly at every width
  (`` i64 -> f64 is lossy; primitive `Rel` friends must convert exactly ``), as integer targets require of theirs (ADR
  0024).

### Non-goals

- No bit operations, `non_zero` or any `storage` but `default`, closure proofs (`proven`, `prove`, `max_proof_budget`),
  `refine` (ADR 0006), or overlays other than `int`, `point`, and `checked`
  (`float types support only the int, point, and checked overlays`), so no `step` overlay and no `Step` (ADR 0014); each
  is a targeted error.

## Evidence

+--------------------------------------------------+----------------------------------------------------------+
| Choice                                           | Instructions                                             |
+==================================================+==========================================================+
| `cmp`, branchy (chosen)                          | 7 / 4 / 10 (x86_64 / aarch64 / armv7, O3), no panic path |
+--------------------------------------------------+----------------------------------------------------------+
| `cmp` via `partial_cmp().unwrap()`               | 15 / 14, plus a panic path                               |
+--------------------------------------------------+----------------------------------------------------------+
| `cmp` via `total_cmp`                            | 15 / 10, and wrong on ±0                                 |
+--------------------------------------------------+----------------------------------------------------------+
| `Hash` of `(raw + 0.0).to_bits()`                | 4 (x86_64 / aarch64)                                     |
+--------------------------------------------------+----------------------------------------------------------+
| `Ord::max` / `min` / `clamp` (chosen)            | 2 / 3 / 12 (x86)                                         |
+--------------------------------------------------+----------------------------------------------------------+
| inherent NaN-propagating `max` / `min` / `clamp` | 9 / 10 / 20 (x86)                                        |
+--------------------------------------------------+----------------------------------------------------------+
| float → int, bounds tested before the round trip | 1–2 more than the round trip first (O1/Os/Oz)            |
+--------------------------------------------------+----------------------------------------------------------+

The extremes and the hull a float domain clamps into (`ResolvedFloatDomain::extremes`, `interval`) are read from its
candidates (the breakpoints of both signs, each with its neighbours) sorted by `total_cmp`. Where the domain is a union
of intervals on the value, each interval marks the run of candidates it covers by binary search instead of every
candidate evaluating the whole domain, which was `12n × n` for `n` intervals. Measured 2026-12-12 with
`xscript/macro_cost_bench/bench.py --runs 3 --cases float4800` (one `f64` `float` whose domain is a union of 4800
intervals; best of 3 of `touch` and `cargo +nightly rustc --profile check -- -Ztime-passes`, dependencies built, proc
macro unoptimized as in the `dev` profile; rustc 1.102.0-nightly (cb1dc3302 2026-12-11), x86_64-unknown-linux-gnu):
`cargo check` 5.49 s and `macro_expand_crate` 3.77 s on `wt/base10` (commit `3a7f03d`), 2.13 s and 0.42 s after. The
rest of the check is rustc on the 4800-interval condition. The results are unchanged (`t_float`).

The format constants (`RADIX` … `MAX_10_EXP`, `CORE_FLOAT_CONSTS`, dropped 2026-12-12) were one `impl` block of seven
`const`s: 636 of the 55,653 bytes (1.1%) of one `#[typekin::float] struct F(f64)` expanded at `cf7f0a0`
(`xscript/phase8_bench/bench.py --expand --shape float`, `-Zunpretty=expanded`). 100 such declarations
(`bench.py --runs 5 --shape float`; method, toolchain, and trees as in ADR 0022's Evidence): `cf7f0a0` 1.27 / 1.33 s
(least / median `cargo +nightly check`) and 5,849,240 bytes of expansion, `0720b2a` 1.19 / 1.23 s and 5,231,200 bytes
(6% and 11% less). No flag restores the constants, and most of that difference is the rest of the commit: `From` and
`TryFrom` in place of `Into` and `TryInto`, `MIN`/`MAX` on unvalidated floats, and the provided `Make` methods (nine
`make` and nine `try_make` bodies fewer per declaration). The constants' 1.1% has no measurable effect on the check.

### Closed `min`, `max`, `clamp`, and `signum`

Instructions of one probe per forward (`xscript/select_asm/count.py`): a `#[no_mangle]` function calling it, built with
`cargo +nightly rustc --release` (opt-level 3, `codegen-units = 1`, `-Z merge-functions=disabled`) for
x86_64-unknown-linux-gnu with rustc 1.102.0-nightly (cb1dc3302 2026-12-11), counted in the emitted Intel-syntax assembly
(lines of the body that are not labels, directives, or comments; the cold panic path included). The counts are
deterministic, one build each. Before is `wt/base10` (`3a7f03d`), which validated every result; after is the change that
added `Structural::Select` and `Structural::Signum`.

+----------------------------------------------------------+--------+-------+
| Probe (domain)                                           | before | after |
+==========================================================+=======:+======:+
| `min` (`0.0..=1.0`, `without = ord`)                     | 20     | 9     |
+----------------------------------------------------------+--------+-------+
| `max` (`0.0..=1.0`, `without = ord`)                     | 20     | 9     |
+----------------------------------------------------------+--------+-------+
| `clamp` (`0.0..=1.0`, `without = ord`; core's bounds     | 31     | 20    |
| panic stays)                                             |        |       |
+----------------------------------------------------------+--------+-------+
| `min` (`!{0.5}`, NaN of both signs)                      | 17     | 9     |
+----------------------------------------------------------+--------+-------+
| `signum` (`-1.0..=1.0`)                                  | 19     | 9     |
+----------------------------------------------------------+--------+-------+

## Rejected alternatives

- **`Eq`/`Ord`/`Hash` on NaN-able types via `total_cmp`/bits (ordered-float style).** Semantically surprising, and it
  diverges from `PartialEq`.
- **`cmp` via `partial_cmp().unwrap()`.** Twice the instructions plus a panic path (Evidence).
- **`cmp` via `total_cmp`.** More instructions and wrong: `-0.0 < +0.0` contradicts `Eq`.
- **`cmp` via `unreachable_unchecked` / assume hints in `raw()`.** As fast as the branchy form but unsound: in-module
  code can construct `Unit(f64::NAN)` safely.
- **Hashing raw bits.** Breaks `Hash`/`Eq` agreement on ±0.
- **Inherent NaN-propagating `min`/`max`/`clamp` on NaN-free types.** They would shadow `Ord`'s faster ones (Evidence).
- **`Err` on NaN in `try_into_f32`.** `Ok` (NaN kept) was chosen; no further reason recorded.
- **Integral's plain `as` round trip for float → int.** Accepts `2^63` (saturates to `i64::MAX`), verified.
- **Bounds checked first (`r >= LO && r < HI` before the round trip).** The first form considered; 1–2 extra
  instructions at O1/Os/Oz (Evidence).
- **An unfolded `-(MIN as F)` bound.** Changed LLVM's instruction order at O2/O3.
- **Lossy `Rel`/`Math` friends.** Comparisons and arithmetic must not silently round, so `Rel` and `Math` need an exact
  source.
- **Per-element validation in `Sum`/`Product`.** Slower, no semantic gain; the unvalidated fold is identical to raw
  `iter().sum::<f64>()`.
- **`Sum`/`Product` off by default.** On by default was chosen; no further reason recorded.
- **Forwarding `Self`-typed constants.** A domain can make them invalid (`NAN`, `MAX`).
- **Folding queries on `pub`-field types.** Users can store any value, so the answer would lie.
- **`math = nightly` as a provider value.** The float math of `::core::fNN::math` is one of several nightly-only items;
  `with = nightly` permits them all with one flag (ADR 0010), so `math` keeps only the stable choices.
- **No published float domain, float `Within` sources rejected** (until 2026-12-17; superseded). A float wrapper
  published no `Within` form, so friends between floats always validated. The `FloatDomain`'s exact bit-pattern
  intervals and zero/NaN flags decide containment without rounding (F1, F2, F3, F5; ADR 0026). Float `Rescale` stays
  rejected (ADR 0027).
- **Inexact float calculations in proofs (narrowings, float → integer, float `Rescale`).** `f64 → f32` and float →
  integer `Within`, and `Rescale` with float sources or targets, as considered on 2026-12-17. Correct float arithmetic
  for every use case at once is too hard to get right; typekin computes a float only where the conversion is exact (F2),
  and validates the stored value otherwise.

## Consequences

- `Ord` and `Hash` cost nothing beyond raw comparisons; NaN-able types simply lack them.
- Below O2 the `#[inline(always)]` layer alone changes instruction selection for checked conversions, so assembly tests
  compare O1/Os/Oz against an inline-layer control and O2/O3 against raw code (`asm_case_my_i32.rs`).
- Integral↔float newtype friends fail with rustc's missing-`Into` error; the macro cannot see a friend's kind, so there
  is no targeted error.
- "Checked conversions reject NaN" applies to float → int, not to `try_into_f32`.
- Open: `classify()` is not folded, and the forwarded constants carry no doc line saying they describe the primitive
  float, independent of `domain`.
