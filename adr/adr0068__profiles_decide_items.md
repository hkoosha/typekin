# ADR 0068: Profiles decide operators and item groups

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/zmachinery/zz_flags.rs` (`FlagRow::preset_on`, `preset_off`, `Flag::of`),
  `typekin-macros/src/integral/cfg.rs` (the `IntegralFlag` rows, `COUNTER`, `CLAMPED`, `UNSATURATED`),
  `typekin-macros/src/integral/items.rs` (`make_make_clamped`, `make_from_f64_clamped`, `first_error`),
  `typekin-macros/src/integral/proof.rs` (`prove_target`), `typekin-macros/src/duration.rs`
  (`make_from_count_clamped`); supersedes the matching flags of ADR 0009, 0011, 0012, 0022, 0033, 0037, 0049, 0050,
  0054, and 0055

## Context

After ADR 0065 and ADR 0067, integral still had flags that switched single items or single operators: `math_add` …
`math_xor`, `math_not`, `math_neg` (one per operator), `first`, `fn_next`, `fn_saturating_next`, `fn_checked_next`,
`fn_make_clamped`, `fn_from_f64_clamped`, and `map`; duration had `fn_from_count_clamped`. The profiles use most of them
as presets (`sequential` turns operators off, `counter` turns the counter API on, `nominal` turns `map` and the clamping
constructors off). The owner's decision: a profile may enable or disable these as it wishes, and the configuration
surface exposes nothing about them; the clamping constructors exist wherever they can.

## Decision

- Those integral flags are preset flags: rows built with `FlagRow::preset_on` / `preset_off`, which `Flag::of` never
  returns, so `with`/`without` report them as unknown flags. Their names stay in the rows for `Debug` output only.
- Profiles keep setting them through their presets; in a profile list a profile only turns presets on or off, so a
  later profile never restores an operator an earlier one removed. `counter` turns the counter API on beside any other
  profile; circular profiles and `version` clear it.
- The denials that guarded an explicit `with` (`saturating`'s `%` and bitwise operators, circular counter and clamping,
  unsigned `Neg`) became plain clears; the clamping constructors are dropped silently where the domain is not one
  interval. `counter` beside `valid` callbacks is an error without a flag to suggest.
- `prove = [..]` names an operator by its `core::ops` method: `add`, `sub`, `mul`, `div`, `rem`, `bitand`, `bitor`,
  `bitxor`, `shl`, `shr`, `not`, `neg` (`div(u8)` for a right-hand side), beside the `core_int` methods.
- Duration's `fn_from_count_clamped` is gone: `from_count_clamped` exists wherever the domain allows. Its opt-in
  operators (`math_add` …) stay, since duration has no profiles.
- Kept as user flags: groups (`core_int`, `core_float`, `checked_all`, `domain_consts`, `assign`, `self_math`,
  `self_bit`, …), trait flags (`debug`, `hash`, `as_ref`, `range`, …), `lit_macro` (a `pub` type's macro is exported
  into the crate root), and `default_or_panic`.

## Consequences

- An operator set is chosen by profile: `profile = [circular, point]` replaces `circular` with `without = math_add`
  (`examples/my_tcp.rs`); a circular type with bitwise operators is no longer expressible.
- The counter API on another profile comes from listing `counter` in `profile`.
- Fewer diagnostics: the explicit-request errors of these flags had nothing left to check.

## Rejected alternatives

- **Group flags `arith`, `bitwise`, `neg`.** They would let a caller re-enable operators a profile removed; the owner
  chose profiles as the only source.
- **One `next` flag for the counter API.** Same reason.
