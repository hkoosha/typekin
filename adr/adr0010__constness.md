# ADR 0010: Constness levels express compiler compatibility

- Status: Accepted

## Context

Rust stabilizes constant evaluation in pieces. One release might make a numeric operation and an unrelated text
operation usable in constants. The two share a release date, not a purpose, a trait or a common dependency in typekin. A
library targeting that release should be able to use both without raising the minimum Rust version for everyone else.

A generated `const fn` is observable by downstream callers. That does **not** make a `konst` level a way to design or
freeze a library's public API. The level answers which Rust facilities the expansion may rely on, not which methods the
library author wants to promise as `const`.

## Decision

### Select a compiler baseline per declaration

`konst = stable_YYYYMMDD` selects a supported stable Rust release by its release date. Use the constant-evaluation
facilities available at that baseline throughout the declaration, including embedded types. A date names a milestone
recognized by typekin, not an arbitrary cutoff or the date of the build.

Stable milestones are **strictly increasing**. Each includes every const capability of the preceding milestone and adds
at least one. A release that adds nothing usable by typekin needs no level. The comparison is across typekin as a whole:
a particular wrapper may gain nothing. The milestones need not coincide with method groups (ADR 0022).

Omitting `konst` selects the highest stable level supported by typekin's minimum Rust version. A declaration can target
a newer stable compiler explicitly. Installing a newer compiler does not advance the selection, and using an older one
never causes a silent downgrade. The level does not lower typekin's own minimum Rust version.

Reserve unsuffixed `stable` for **complete stable const support**, not as an alias for the newest date. It makes every
eligible operation const without unstable Rust. Once that level is available at the minimum supported compiler, it is
the default. The dated levels are transitional compatibility options, deprecated in favor of `stable` and removed in
typekin 2.

### Keep distinct choices separate

- `none` makes no demand for constant evaluation of configurable operations.
- `read` uses the portable default except on paths that invoke caller-supplied validation or parsing. It addresses the
  need for runtime callbacks without giving up constant reads. Without those callbacks it behaves like the default.
- `nightly` permits unstable constant-evaluation facilities. `with = nightly` separately permits unstable facilities
  unrelated to constness. Neither implies the other.

A level cannot make an owner support an impossible operation or make a callback const. Rust checks calls made from
constant contexts. Typekin does not inspect callback bodies or silently weaken the selected behavior. Sharing code must
preserve the constant calls available at the selected level (ADR 0041). Domain publication and required proofs remain
compile-time obligations independently of this setting (ADR 0026).

## Rejected alternatives

- **Per-feature `konst_*` flags in `with` and `without`.** These let callers curate a public const API but require
  independent choices for interdependent operations, their related forms and shared implementations. That is not the
  purpose of compatibility levels. Keeping an old date to avoid a particular callback requirement would turn an
  accidental collection of stabilizations into a permanent feature switch.
- **A moving `progressive` level or automatic selection by compiler or Cargo feature.** A local toolchain upgrade or
  another dependency could change what the declaration requires without changing its stated compiler baseline.
- **Use `stable` for a partial baseline.** One name cannot distinguish the portable default, a newer stable compiler and
  complete support. Omission already expresses the portable choice.
- **A boolean, one switch for all unstable features, or mandatory selection.** None lets a declaration opt into just the
  compiler capabilities it needs while leaving ordinary stable declarations unannotated.
- **Downgrade on non-const calls or move constant operations into non-const traits.** Both hide incompatibilities
  instead of making the declaration's requirements explicit.

## Consequences

Choose a date for the compiler the crate supports, not for the particular mix of methods it happens to enable. A library
that promises specific constant calls should test those calls on its minimum compiler. A validator that must remain a
runtime function calls for `read` or `none`, not indefinite retention of an older stable milestone.
