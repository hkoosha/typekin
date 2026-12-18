# ADR 0041: Three expansion modes; facet traits are the default

- Status: Accepted (implemented)
- Date: 2026-12-17
- Related: `typekin/Cargo.toml` and `typekin/src/lib.rs` (the facade, its `facet*` features, `typekin::prelude`),
  `typekin-facet/src/lib.rs`, `typekin-macros/src/integral/cfg.rs` (`facet_forwards`, `facet_counter`, `facet_conversions`),
  `typekin-macros/src/integral/items.rs` (`facet_map`), `typekin-macros/src/integral/compute.rs` (`Placement`, `slot_plan`,
  `counter_placement`), `typekin-macros/src/integral/forward.rs` (`forward_placement`),
  `typekin-macros/src/zmachinery/facet/rows.rs` (`ROW_TRAITS`), `typekin-macros/src/integral/flags.rs` (the `external` flag),
  `typekin-macros/src/ztests/e2e/asm_case_facet_*.rs`, `xscript/facet_bench/bench.py`, `xscript/macro_cost_bench/bench.py`;
  ADR 0005, ADR 0008, ADR 0010, ADR 0014, ADR 0020, ADR 0022, ADR 0023, ADR 0026, ADR 0038, ADR 0040

## Context

ADR 0038 made facet traits opt-in (`with = external`): the default expansion is self-sufficient and every type compiles its own
copy of the forwards, conversions, counter, operator dispatch, and friend protocols. ADR 0038's measurements show what
that costs: the facet crate halves the expansion and cuts `cargo check` by a quarter or more, with identical `.text`. The
default thus charges every user the slower, larger expansion to spare a dependency that most users would take.

Two things kept facet traits opt-in. Moving a row into a facet trait loses stable constness (trait methods are `const`
only under `konst = nightly`), and the proof module lived in `typekin-facet`, so a crate without the facet crate still needed
part of it. Proofs now read domains through the compile-time crate `typekin-proof` (ADR 0026), so neither the proofs nor
a crate without the facet crate need `typekin-facet`.

## Decision

### Three modes

| Mode | Selected by | What it is |
| --- | --- | --- |
| Inline | `without = external` | the inline expansion; no `typekin-facet` item named anywhere |
| Facet, stable const (**default**) | nothing | forwards to `typekin-facet` wherever that costs no stable constness |
| Facet, nightly | `konst = nightly` (and `typekin`'s `facet_nightly` feature) | everything through `const` facet traits |

- **R1. Proofs in every mode.** Every mode depends on `typekin-proof`, a compile-time-only crate (associated constants
  and `const fn`s; nothing in the binary). Every mode publishes its domain (`IntKin`, `FloatKin`, `TextKin`; ADR 0026),
  is a proof source and target, and keeps closure proofs (`proven`, `prove`, `check_free`, structural `Neg`/`abs`; ADR
  0005), `Within`, `Rescale`, `typekin` friends, and packed wrapper fields. "Inline" drops only what forwards to
  `typekin-facet`: facet forwards, operator dispatch, the facet friend protocol, and the `Typekin` trait; their inline
  versions stay. A type in one mode proves from a type in any other.
- **R2. Selection.** `without = external` turns the `external` flag off; omitted, it is on. `konst = nightly` beside the facet crate is
  the nightly mode (ADR 0038's `konst_facet`). No new key. The flag is wrapper-wide as before: the bitflag root forwards
  it, the packed core embeds it. No Cargo feature changes a declaration's mode. The build's `TYPEKIN_NO_UNSAFE` kill
  switch (ADR 0011), no feature, forces `unsafe_code = deny` and leaves every mode as it is.
- **R3. Facet settings.** `external_path`, `facet_std`, `facet_alloc`, `facet_serde`, `facet_nightly` keep their meaning. `external_path`
  beside `without = external` is an error at the path (`` `external_path` requires `external`; remove `without = external` ``).
- **R4. Placement keeps stable constness.** In the default mode every function that `konst = stable` makes `const` in
  the inline expansion stays inherent and inline (`Placement::Inline`); only what is non-const anyway, or has no inline
  form worth keeping, moves to the facet crate. One owner decides placement per row, slot, and counter (`Placement`, ADR
  0020); the predicates (`facet_forwards`, `facet_counter`, `facet_map`, `facet_conversions`, `forward_placement`, `slot_plan`,
  `counter_placement`) take the three-mode rules. Operators move (their `core::ops` impls stay generated and forward in
  one call, ADR 0038); comparisons forward to `facet::Compare` except the derives and the float written methods (ADR 0019).
  The nightly mode moves everything to `const` facet traits. The full list of rows and where each lands in the default
  and nightly modes is reviewed before the default flips.
- **R5. Prelude.** `typekin::prelude` re-exports the facet prelude (when the `facet` feature is on) and the three `Kin`
  traits. Examples and docs lead with `use typekin::prelude::*;`.

### Crate features

- `typekin`: `facet` is a default feature and enables the optional `typekin-facet` dependency. `facet_std`, `facet_alloc`,
  `facet_serde`, `facet_nightly` are unchanged. `typekin-proof` is always a dependency. `facet_nightly` enables its `nightly`
  feature for the const methods of ADR 0026; ordinary implementations still compile in that mixed graph.
- The inline mode needs only `typekin-macros` and `typekin-proof` (`typekin = { default-features = false }`), and
  compiles on the `rust-version`.
- A default-mode declaration without the `facet` feature fails at `::typekin::facet`, rustc's unresolved path. A
  `typekin-macros` feature mirroring `typekin/facet` may turn that into a typekin error at the declaration ("the facet crate is
  off; add `without = external`"); it never changes which mode a declaration gets.
- Features are additive: under feature unification another crate in the graph can turn `facet` on, never a declaration's
  mode.

### No compatibility code

The default flips in one change (AGENTS.md): every declaration without `with = external` moves to the default mode,
`with = external` stays accepted as the default spelled out, and no alias, shim, or deprecated path keeps the inline default.
Tests, fixtures, and examples follow; method calls on moved groups need the prelude.

### Assembly coverage (A1)

- Default mode: the full matrix of ADR 0040; the `asm_case_facet_*.rs` cases become the primary ones.
- Inline: today's inline cases.
- Nightly mode: the existing `konst = nightly` case (`my_u64_const`) and the `facet_ops` cases under `konst = nightly`.
- Opt-levels 1, 2, 3, and s must match; 0 differs. ADR 0038's recorded "not longer" cases stay.

### Gate M

The default flips only after a measurement confirms that facet output is smaller and faster to compile than inline
output once the proof engines are compiled once in `typekin-proof` (ADR 0026): expansion size, `macro_expand_crate`, and
`cargo check` time, with `xscript/facet_bench/bench.py` and `xscript/macro_cost_bench/bench.py` on the standard shapes and
a `Within`-heavy one. If it does not, the default is revisited before any placement changes.

## Evidence

Gate M, after the engine move and before changing placement, on `rustc 1.102.0-nightly (09a4ad6b6 2026-12-16)`.
`python3 xscript/macro_cost_bench/bench.py --gate --runs 3` and
`python3 -B xscript/facet_bench/bench.py --gate --runs 3 13`; incremental off, dependencies warm, best of three per column.
Sizes are `-Zunpretty=expanded` bytes, times in seconds. In each pair the inline result comes first. All nine workloads
got smaller and faster to check, so the default flips.

| Workload   | Expanded bytes     | `macro_expand_crate` | Check wall    |
| ---------- | ------------------ | -------------------- | ------------- |
| u32v100    | 10504950 / 4163308 | 0.826 / 0.430        | 2.467 / 1.243 |
| int100     | 7571707 / 2607107  | 0.598 / 0.264        | 1.891 / 0.840 |
| float100   | 6579055 / 2801569  | 0.548 / 0.293        | 1.683 / 0.917 |
| bitflag100 | 6993227 / 3402887  | 0.500 / 0.297        | 1.901 / 0.986 |
| text100    | 2738533 / 2444533  | 0.209 / 0.193        | 0.594 / 0.538 |
| friend100  | 10544429 / 4213967 | 0.808 / 0.429        | 2.399 / 1.208 |
| hole100    | 10157037 / 3681013 | 0.795 / 0.406        | 2.324 / 1.105 |
| within100  | 11416105 / 6359766 | 0.885 / 0.598        | 2.591 / 1.693 |
| integer13  | 830002 / 426130    | 0.067 / 0.042        | 0.189 / 0.128 |

With final placement, the same commands on `rustc 1.102.0-nightly (781473635 2026-12-17)`, `without = external` first and
the facet crate second. The facet crate still reduces expansion size, expansion time and check time on all nine workloads.
The benefit is smaller than before placement: the default now also emits stable const methods and the overrides needed
for assembly parity. The 33 ms check-time difference for 100 text declarations is not a guarantee for individual builds.

| Workload   | Expanded bytes     | `macro_expand_crate` | Check wall    |
| ---------- | ------------------ | -------------------- | ------------- |
| u32v100    | 10364457 / 7626813 | 0.773 / 0.617        | 2.329 / 1.807 |
| int100     | 7420479 / 4834229  | 0.577 / 0.418        | 1.793 / 1.255 |
| float100   | 6638213 / 4905823  | 0.538 / 0.438        | 1.620 / 1.266 |
| bitflag100 | 6843547 / 5169467  | 0.479 / 0.391        | 1.786 / 1.330 |
| text100    | 2663984 / 2475874  | 0.202 / 0.193        | 0.572 / 0.539 |
| friend100  | 10403942 / 7677478 | 0.795 / 0.637        | 2.412 / 1.870 |
| hole100    | 10017523 / 7118205 | 0.789 / 0.613        | 2.356 / 1.764 |
| within100  | 10986385 / 9529779 | 0.836 / 0.754        | 2.540 / 2.268 |
| integer13  | 809863 / 669289    | 0.066 / 0.057        | 0.186 / 0.168 |

## Rejected alternatives

- **Inline as the default mode** (ADR 0038's opt-in facet): too much code per type and slower compile times for every
  user who does not opt in (gate M).
- **No proofs in the inline mode** (the first reading of "no facet"): proofs need only `typekin-proof` at compile
  time and nothing in the binary; dropping them bought nothing.
- **The facet default moving stable-const functions into non-const traits** (`with = external` under `konst = stable` before
  this ADR): silently loses stable constness for every default user (ADR 0010). R4 keeps them inline.
- **A new mode key** (`facet = none | stable | nightly`): `without = external` and `konst = nightly` already express the
  three modes.
- **A Cargo feature selecting the default mode**: feature unification would let another crate in the graph change a
  declaration's mode.

## Consequences

- Default output depends on `typekin-facet` and needs `typekin::prelude` (or the facet prelude) for moved methods;
  `without = external` keeps every feature but facet forwarding, self-sufficient.
- Constness is the same in the default mode as in the inline mode; only the nightly mode adds `const` trait methods.
- Placement is three-way, so mode-crossing tests pin that a type in each mode proves from and befriends types in the
  others.
- The inline mode needs `typekin` without default features, or the `facet` feature compiled but unused.
