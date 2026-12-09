# ADR 0064: Assignments follow their operator

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/integral/cfg.rs` (`IntegralFlag::Assign`, `Level::slot`, `settle_slots`,
  `IntegralFlag::of_op`), `typekin-macros/src/integral/profile.rs` (`Slot`), `typekin-macros/src/integral/impls.rs`
  (`make_operator`, `slot_forms`); supersedes the assignment-flag bullet of ADR 0022 and D0.2 of ADR 0033

## Context

Each binary operator had its own assignment flag (`assign_add` … `assign_xor`), on by default and independent of its
`math_*` flag, so `without = math_xor` kept `^=` and a slot could hold an assignment without its operator. Ten flags
stood beside the ten operator flags, every category list (`RESTRICTED_OPERATORS`, `UNSATURATED`, `INT_ONLY_FLAGS`,
`ADDITIVE_MATH`, `POINT_OFF`, `ARITHMETIC`) repeated each operator twice, and a slot carried a `regular` bit for the
operator-less case. The owner's review: generate an assignment where its operator is generated, and keep one switch that
turns every assignment off, for types whose operators produce something other than `Self`.

## Decision

- One flag, `assign`, on by default, replaces the ten `assign_*` flags; those names are unknown flags.
- A slot exists only where its `math_*` flag is on. Its assignment exists beside it when the operator is binary, the
  output is `Self`, and `assign` is on; `translate` still drops it at `panic_at = nothing`.
- `without = assign` removes every assignment. An explicit `with = assign` is an error beside a non-`Self` `produce`, at
  `panic_at = nothing`, on a `version`, and where no operator would carry one (`nominal`, every `math_*` off).
- The category lists name operators only; `ARITHMETIC` names `assign` once. `IntegralFlag::of_op` returns the operator
  flag; `OpFlags` and `Slot::regular` are gone.

## Consequences

- `without = math_xor` now also removes `^=`; `+=` without `+` is no longer expressible. A type that wants it writes the
  `AddAssign` impl by hand, as it would any operator typekin does not generate.
- Turning on an operator in a restricted profile (`circular { with = math_xor }`) brings its assignment along.
- Bitflag value types take the flag through `integral = [without = assign]`.
- `duration` is unchanged: its opt-in operators already came with their assignments.

## Rejected alternatives

- **Keep per-operator assignment flags beside the switch.** They only expressed `+=` without `+` or the reverse, which
  no test or example used beyond pinning the flags themselves.
- **No switch at all.** A non-`Self` `produce` already drops assignments, but a type whose operators return `Self` may
  still want them gone (values that are only ever rebuilt, not updated in place).
