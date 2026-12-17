# ADR 0041: Three expansion modes; the runtime is the default

- Status: Accepted (not yet implemented)
- Date: 2026-12-17
- Related: `typekin/Cargo.toml` and `typekin/src/lib.rs` (the facade, its `rt*` features, `typekin::prelude`),
  `typekin-rt/src/lib.rs`, `typekin-macros/src/integral/cfg.rs` (`rt_forwards`, `rt_counter`, `rt_conversions`),
  `typekin-macros/src/integral/items.rs` (`rt_map`), `typekin-macros/src/integral/compute.rs` (`Placement`, `slot_plan`,
  `counter_placement`), `typekin-macros/src/integral/forward.rs` (`forward_placement`),
  `typekin-macros/src/zmachinery/rt/rows.rs` (`ROW_TRAITS`), `typekin-macros/src/integral/flags.rs` (the `rt` flag),
  `typekin-macros/src/ztests/e2e/asm_case_rt_*.rs`, `xscript/rt_bench/bench.py`, `xscript/macro_cost_bench/bench.py`;
  ADR 0005, ADR 0008, ADR 0010, ADR 0014, ADR 0020, ADR 0022, ADR 0023, ADR 0026, ADR 0038, ADR 0040

## Context

ADR 0038 made the runtime opt-in (`with = rt`): the default expansion is self-sufficient and every type compiles its own
copy of the forwards, conversions, counter, operator dispatch, and friend protocols. ADR 0038's measurements show what
that costs: the runtime halves the expansion and cuts `cargo check` by a quarter or more, with identical `.text`. The
default thus charges every user the slower, larger expansion to spare a dependency that most users would take.

Two things kept the runtime opt-in. Moving a row into a runtime trait loses stable constness (trait methods are `const`
only under `konst = nightly`), and the proof module lived in `typekin-rt`, so a crate without the runtime still needed
part of it. Proofs now read domains through the compile-time crate `typekin-proof` (ADR 0026), so neither the proofs nor
a crate without the runtime need `typekin-rt`.

## Decision

### Three modes

| Mode | Selected by | What it is |
| --- | --- | --- |
| No runtime | `without = rt` | the inline expansion; no `typekin-rt` item named anywhere |
| Runtime, stable const (**default**) | nothing | forwards to `typekin-rt` wherever that costs no stable constness |
| Runtime, nightly | `konst = nightly` (and `typekin`'s `rt_nightly` feature) | everything through `const` runtime traits |

- **R1. Proofs in every mode.** Every mode depends on `typekin-proof`, a compile-time-only crate (associated constants
  and `const fn`s; nothing in the binary). Every mode publishes its domain (`IntKin`, `FloatKin`, `TextKin`; ADR 0026),
  is a proof source and target, and keeps closure proofs (`proven`, `prove`, `check_free`, structural `Neg`/`abs`; ADR
  0005), `Within`, `Rescale`, `typekin` friends, and packed wrapper fields. "No runtime" drops only what forwards to
  `typekin-rt`: runtime forwards, operator dispatch, the runtime friend protocol, and the `Typekin` trait; their inline
  versions stay. A type in one mode proves from a type in any other.
- **R2. Selection.** `without = rt` turns the `rt` flag off; omitted, it is on. `konst = nightly` beside the runtime is
  the nightly mode (ADR 0038's `konst_rt`). No new key. The flag is wrapper-wide as before: the bitflag root forwards
  it, the packed core embeds it. No Cargo feature changes a declaration's mode. The build's `TYPEKIN_NO_UNSAFE`
  kill switch (ADR 0011), no feature, forces `unsafe_code = deny` and leaves every mode as it is.
- **R3. Runtime settings.** `rt_path`, `rt_std`, `rt_alloc`, `rt_serde`, `rt_nightly` keep their meaning. `rt_path`
  beside `without = rt` is an error at the path (`` `rt_path` needs the runtime; remove `without = rt` ``).
- **R4. Placement keeps stable constness.** In the default mode every function that `konst = stable` makes `const` in
  the inline expansion stays inherent and inline (`Placement::Inline`); only what is non-const anyway, or has no inline
  form worth keeping, moves to the runtime. One owner decides placement per row, slot, and counter (`Placement`, ADR
  0020); the predicates (`rt_forwards`, `rt_counter`, `rt_map`, `rt_conversions`, `forward_placement`, `slot_plan`,
  `counter_placement`) take the three-mode rules. Operators move (their `core::ops` impls stay generated and forward in
  one call, ADR 0038); comparisons forward to `rt::Compare` except the derives and the float written methods (ADR 0019).
  The nightly mode moves everything to `const` runtime traits. The full list of rows and where each lands in the default
  and nightly modes is reviewed before the default flips.
- **R5. Prelude.** `typekin::prelude` re-exports the runtime prelude (when the `rt` feature is on) and the three `Kin`
  traits. Examples and docs lead with `use typekin::prelude::*;`.

### Crate features

- `typekin`: `rt` is a default feature and enables the optional `typekin-rt` dependency. `rt_std`, `rt_alloc`,
  `rt_serde`, `rt_nightly` are unchanged. `typekin-proof` is always a dependency and has no features.
- The no-runtime mode needs only `typekin-macros` and `typekin-proof` (`typekin = { default-features = false }`), and
  compiles on the `rust-version`.
- A default-mode declaration without the `rt` feature fails at `::typekin::rt`, rustc's unresolved path. A
  `typekin-macros` feature mirroring `typekin/rt` may turn that into a typekin error at the declaration ("the runtime is
  off; add `without = rt`"); it never changes which mode a declaration gets.
- Features are additive: under feature unification another crate in the graph can turn `rt` on, never a declaration's
  mode.

### No compatibility code

The default flips in one change (AGENTS.md): every declaration without `with = rt` moves to the default mode,
`with = rt` stays accepted as the default spelled out, and no alias, shim, or deprecated path keeps the inline default.
Tests, fixtures, and examples follow; method calls on moved groups need the prelude.

### Assembly coverage (A1)

- Default mode: the full matrix of ADR 0040; the `asm_case_rt_*.rs` cases become the primary ones.
- No runtime: today's inline cases.
- Nightly mode: the existing `konst = nightly` case (`my_u64_const`) and the `rt_ops` cases under `konst = nightly`.
- Opt-levels 1, 2, 3, and s must match; 0 differs. ADR 0038's recorded "not longer" cases stay.

### Gate M

The default flips only after a measurement confirms that runtime output is smaller and faster to compile than inline
output once the proof engines are compiled once in `typekin-proof` (ADR 0026): expansion size, `macro_expand_crate`, and
`cargo check` time, with `xscript/rt_bench/bench.py` and `xscript/macro_cost_bench/bench.py` on the standard shapes and
a `Within`-heavy one. If it does not, the default is revisited before any placement changes.

## Evidence

Gate M's measurements are pending: they are taken once the engines move into `typekin-proof` (before the default flips)
and repeated on the finished tree. ADR 0038's Evidence holds the measurements of the opt-in runtime.

## Rejected alternatives

- **Inline as the default mode** (ADR 0038's opt-in runtime): too much code per type and slower compile times for every
  user who does not opt in (gate M).
- **No proofs in the no-runtime mode** (the first reading of "no runtime"): proofs need only `typekin-proof` at compile
  time and nothing in the binary; dropping them bought nothing.
- **The runtime default moving stable-const functions into non-const traits** (`with = rt` under `konst = stable` before
  this ADR): silently loses stable constness for every default user (ADR 0010). R4 keeps them inline.
- **A new mode key** (`runtime = none | stable | nightly`): `without = rt` and `konst = nightly` already express the
  three modes.
- **A Cargo feature selecting the default mode**: feature unification would let another crate in the graph change a
  declaration's mode.

## Consequences

- Default output depends on `typekin-rt` and needs `typekin::prelude` (or the runtime prelude) for moved methods;
  `without = rt` keeps every feature but runtime forwarding, self-sufficient.
- Constness is the same in the default mode as in the no-runtime mode; only the nightly mode adds `const` trait methods.
- Placement is three-way, so mode-crossing tests pin that a type in each mode proves from and befriends types in the
  others.
- The no-runtime mode needs `typekin` without default features, or the `rt` feature compiled but unused.
