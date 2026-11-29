# PLAN_2: typekin features requested by a downstream consumer

These requests came from a medium-sized application that uses typekin
throughout: about 60 wrappers (`int`, `nominal`, `counter`, `limit`, `point`,
`float`, `text`). Each item was code the consumer wrote by hand because typekin
did not generate it.

Every item is implemented (2026-11-29). The ADRs record the decisions and every
deviation from the syntax proposed here; the public docs are the entry points'
doc comments in `src/lib.rs`. G2 (`Within` declared on the source side) was
rejected: ADR 0044.

| Item | What | Record | Example |
| --- | --- | --- | --- |
| G1 | `counter`: `checked_next()` (flag `fn_checked_next`) | ADR 0037, amendment | `my_counter` |
| G3, G4 | message format, `noun`/`message`, `MIN`/`MAX`/`DOMAIN`, text `valid = check -> Reason` | ADR 0035, ADR 0043 | `my_error` |
| P1 | text constraints: `len`, `chars`, `forbid`, `allow`, `case` | ADR 0045 | `my_text_constraints` |
| P2 | parsed text: `parsed = T`, `parsed()` | ADR 0046 | `my_parsed` |
| P3 | `#[typekin::duration]`: a `Duration` in whole units | ADR 0047 | `my_duration` |
| P4 | `#[typekin::bytes]`: `[u8; N]` as fixed-width hex | ADR 0048 | `my_bytes` |
| P5 | `Rescale` friends, `make_clamped`, `from_f64_clamped` | ADR 0049 | `my_rescale` |
| P6 | `#[typekin::version]`: `supported`, `current`, `require_supported` | ADR 0050 | `my_version` |
| L1 | const `valid` callbacks in `refine = [domain = SET, valid = ..]` | ADR 0041, amendment | `my_refine` |
| L2 | `examples/*_exp.rs` regenerated | | all |

## Deviations worth knowing

- P1: `case` is ASCII-only; no presets (`token`, `label`, `printable`); text
  constraints and a literal `domain` are mutually exclusive.
- P2: `valid` callbacks keep taking `&str`; `parsed()` re-parses (no
  `store_parsed`).
- P3: the Serde `with` module is `{type}_serde` beside the type (a module cannot
  live inside a type); `try_from_count` has its own `{Type}CountError` under
  `error = Name`, so no `Result` grows; `from_str` reads a plain count.
- P4: `len` is optional and must match the field; with `valid`, the constructors
  are `try_from_bytes`/`TryFrom`; parsing errors carry their context in
  `{Type}ParseError` (or `Name` without `valid`).
- P5: `round` is wrapper-wide (the friend grammar has no per-friend keys);
  `Rescale` grants no `Make`; targets with `refine`, floats, and facets are
  rejected; clamping constructors are on by default wherever the accepted domain
  is one interval.
- P6: unsigned fields only; the error carries the raw value
  (`{Type}Unsupported(pub Raw)`), named by `error = Name`.
- L1: the grammar is `refine = [domain = SET, valid = CALLBACKS]`; the proof
  enumerates at most 65536 values per pointer width outside `domain`.

## Out of scope

- Runtime-dependent bounds, such as a value whose maximum depends on another
  field selected at run time. Leave them to the consumer.
- Anything about the consumer's own types beyond the shapes described here.
