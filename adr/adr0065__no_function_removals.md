# ADR 0065: Group flags instead of per-function removals

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/zmachinery/zz_flags.rs` (`FlagSettings::parse`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`Form`), `typekin-macros/src/integral/forward.rs` (`make_forwards`),
  `typekin-macros/src/integral/impls.rs` (`operator_checked_forms`), `typekin-macros/src/text/maker.rs`
  (`make_forwards`); supersedes the `without = fn_<name>` part of ADR 0018, the removal bullets of ADR 0033 and ADR
  0037, and ADR 0051's rule on removals under `rt`

## Context

`without = fn_<name>` removed one generated function that forwards to `core` or `String`: every row of the forward
tables, its `checked_` form, each operator's checked form, and every text method, a few hundred names in all. Each
removal had to be keyed by form and name (`FlagGrammar`, `Forward`, `Removals`), layered through profile bodies, checked
against what the configuration generates ("removes nothing"), refused with `with`, and refused under `rt`, where a
runtime trait brings all its methods. The owner's review: keep the group flags (`core_int`, `core_float`, …) and drop
the per-function names.

## Decision

- `with`/`without` take only a family's flags. A `fn_*` name that is no flag of the family's table (`fn_next`,
  `fn_make_clamped`, `fn_conv_into`, … stay flags) is an unknown flag, like any other name.
- Integral and float forwards follow their group: `core_int`, `core_float`, `float_math`, `core_ascii`. An operator's
  checked form follows its operator and `checked_all`.
- Text generates the methods its owner has (`TextOwner`), none under `rt`, with no flag of their own.
- `Forward`, `Removals`, `FlagGrammar`, and the removal parts of `FlagSettings` are gone; `Form` stays for generated
  names.

## Consequences

- A caller who wants their own `count_ones` turns `core_int` off and writes the methods they keep. That is the same
  trade the runtime already made: under `rt` a group was all or nothing.
- A text type always has its owner's reads and, for a `String`, its validated edits; they cannot break the invariant
  (ADR 0056), so there was nothing to protect by removing one.
- Fewer diagnostics: "removes nothing", "only removes", and the `rt` removal error had nothing left to check.

## Rejected alternatives

- **Text group flags** (`text_reads`, `text_edits`). Nothing asked for them; a group flag can be added as a `FlagRow`
  when a use appears.
- **Keep removals for checked forms only.** `checked_all` and the operator flags already decide them.
