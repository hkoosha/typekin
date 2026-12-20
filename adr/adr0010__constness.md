# ADR 0010: Constness levels express compiler compatibility

- Status: Accepted

## Context

Constness levels represent compiler compatibility requirements. Operations that become const in the same Rust release
need not be logically related. A single release can enable constant evaluation of both a numeric operation and a text
operation, for example.

Downstream crates can depend on a generated function being const. The compiler baseline determines which Rust facilities
the declaration may use. It does not define a functional grouping or select which methods a library guarantees as const
in its public API.

## Decision

### Declaration-level selection

- `none` opts out of configurable constness. Use it when a generated constant operation would have to call a runtime
  validator or parser.
- `stable_<major>_<minor>` targets a supported stable Rust milestone. For example, `konst = stable_1_97` selects the
  constant-evaluation facilities available in Rust 1.97. The suffix corresponds directly to Cargo's `rust-version`.
- `nightly` also permits unstable constant-evaluation facilities. It is a distinct level only while it adds capabilities
  beyond stable Rust.

Omitting `konst` selects the highest stable milestone supported by typekin's minimum supported Rust version (MSRV).
Raising that minimum can advance the default. An explicit selection stays at the chosen compiler baseline. Selecting a
newer milestone does not raise typekin's own MSRV; selecting an older one cannot lower it.

The choice applies to the whole declaration, including embedded types. Neither the compiler running the macro nor Cargo
feature resolution changes the selected level. Unsupported operations fail to compile. Stable levels exclude unstable
const facilities even on a nightly compiler.

### Stable milestones

The sets of const capabilities increase strictly in Rust version order. Each milestone includes every capability of its
predecessor and adds at least one. A release with no additional capability for typekin has no separate level. Individual
wrappers may be unaffected by a milestone, and the additions can span multiple method groups (ADR 0022).

Reserve `stable` without a suffix for complete stable const support, when every eligible operation can be const without
unstable Rust. Until then, partial milestones use explicit version suffixes. Once the MSRV supports the complete level,
`stable` is the default and the versioned spellings are deprecated in its favor. Typekin 2 removes those spellings. The
milestone model assumes no particular stabilization schedule.

### Unstable facilities and compile-time requirements

`with = nightly` permits unstable facilities unrelated to constness. Neither it nor `konst = nightly` implies the other.
The declaring crate supplies any required Rust feature gates.

The owner must support the selected operations, and callbacks invoked in constant contexts must be const-callable. Rust
checks those calls. Typekin does not inspect callback bodies or adjust the level based on their contents. Shared
implementations preserve the constant calls available at the same level inline (ADR 0041). Domain publication, required
proofs and validation of declared constants remain compile-time obligations under `none` (ADR 0026, ADR 0028).

## Rejected alternatives

- **`read` as a separate level.** Exempting calls to user code from constant evaluation would select methods by their
  validation dependencies. Those dependencies can also occur on reads, as in packed field access (ADR 0029).
- **Per-feature `konst_*` flags in `with` and `without`.** These require separate rules for related operations, their
  helpers and shared traits. Retaining older levels to avoid specific callback requirements would give compiler
  milestones the same role without grouping operations by their dependencies.
- **Calendar-based names.** Translating a release date to the minimum Rust version in a manifest requires a separate
  lookup.
- **A moving `progressive` level or automatic selection by compiler or Cargo feature.** A toolchain upgrade or a change
  in the dependency graph could introduce a const requirement on a runtime callback in an unchanged declaration.
- **Use `stable` for a partial baseline.** The name would not identify which compiler supports the selected operations.
  Omitting the setting already selects the MSRV-compatible level.
- **Combine all unstable features under one switch.** Requiring an unstable operation does not imply a need for unstable
  constant evaluation, or vice versa.

## Consequences

A library targeting a newer Rust version can select that baseline explicitly. A library that guarantees particular
constant calls should test those calls on its minimum compiler. Selecting `none` for a runtime validator also disables
configurable constant reads.
