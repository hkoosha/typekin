# ADR 0008: Failure reporting with the `checked` overlay

- Status: Accepted

## Context

Doubling a `u8` value limited to `1..=200` can fail in two ways. Doubling 120 gives 240, which the type rejects.
Doubling 160 exceeds `u8` itself. With overflow checks disabled the latter can even appear to succeed, since the wrapped
value 64 is valid. A fallible method at one call site cannot rule this out in other expressions.

## Decision

### Reporting does not choose the arithmetic

The first decision is what doubling 160 *means*. For ordinary byte arithmetic the mathematical result does not fit. For
wrapping arithmetic it is 64 by definition; for saturation at the domain boundary it is 200. Treating every overflow as
a failure would silently replace the latter two operations with a different arithmetic. Conversely, testing membership
after an ordinary addition would lose the evidence that it overflowed.

`checked` therefore governs how regular operations report failure, independently of the order in which the arithmetic
and reporting overlays were chosen. Where arithmetic can fail, the operation detects that failure before information is
lost, in every build. Where a candidate exists, the type still decides whether to accept it. This is a declaration-wide
contract; choosing a `checked_*` method for a single call is a different decision (ADR 0021).

### Which failures callers can distinguish

A reporting operator returns a `Result` so an expression can propagate failure with `?`. Doubling 120 gives
`Err(Some(240))`: a caller may want the rejected value. Doubling 160 under ordinary arithmetic gives `Err(None)`: there
is no byte to return. A generated error type preserves this distinction. A fold reports the first failing step, since a later
operation could otherwise move an invalid intermediate back into range.

### When a reporting form is unnecessary

Named functions keep their signatures. A form that would have to panic is absent, and explicitly requesting it conflicts
with `checked`. But consider a failure counter with a maximum-attempts setting known to be in `1..=32`. Asking for
fallible increments should not force the caller to write `try_of(max).expect("proven")` to initialize a wider counter. A
required `Within` proof makes `of` safe for that source without granting it to arbitrary inputs.

The distinction is whether the guarantee is part of the contract. An optional closure proof may succeed or fail as the
analysis budget changes; it cannot choose the return type. Ordinary reporting operations still validate. Saturation into
the domain, on the other hand, guarantees a valid candidate by definition. Only an operation such as division with a
possibly zero divisor still needs a failure channel (ADR 0016).

### A panic that only the compiler can meet

Every type with a constant `try_make` has the hidden function `__make_or_panic`, which panics on an invalid value (ADR
0034). It exists under `checked` too, although a form that would have to panic is otherwise absent. `checked` promises
that no call of the type's API panics while the program runs. The function is not part of that API: it is hidden and
undocumented, and `lit!` only calls it in a constant, where the panic stops the build. Leaving it out would protect no
running program, and would take compile-time checks away from the types whose authors care most about failures.

## Rejected alternatives

- **A separate panic setting, flag or checked twin of each entry point.** Each duplicates the overlay mechanism for
  combining independent choices about an operation.
- **Intermediate panic levels.** Division by zero could still panic, or unchecked overflow could appear to succeed when
  the wrapped result happens to be valid.
- **`Option` alone or individual fallible methods.** The former erases the difference between the two failures; the
  latter leave operator syntax outside the contract.
- **`Result` on every function or removal of infallible forms.** Either forces error handling even for conversions whose
  proof excludes failure.

## Consequences

Callers can propagate operator failures with `?` but lose forms such as assignment that have no error channel. The
guarantee does not cover panics inside caller code or convert failed compile-time obligations into runtime errors.
