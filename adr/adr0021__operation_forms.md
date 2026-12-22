# ADR 0021: Regular operations and checked methods

- Status: Accepted

## Context

For a `u8`-backed type limited to `1..=100`, adding 90 and 20 gives a representable but invalid 110. Multiplying them
overflows `u8`. A caller may want to take the same fallback in both cases for one expression without changing how every
operator on the type reports errors.

## Decision

### A single attempt

The fallback in the example needs one bit of information: did this calculation produce a usable answer? Keeping the
rejected 110 would be useful for diagnosing the input, but not for selecting that fallback. This is the same question
answered by a primitive's `checked_add`, extended to include the type's validation.

An operation has one regular spelling and, where applicable, a `checked_*` method for a single attempt. A standard trait
owns the regular spelling when it defines the operation. An inherent method with the same name would take precedence in
method lookup and could disagree with operator syntax.

The checked method returns `Option<T>`, where `T` is the successful output. Missing arithmetic results and rejected
values of the type both give `None` in every build. Wrapping arithmetic still wraps: a wrapped value exists, whereas
division by zero has no value. For saturating operators the checked method instead tests the unclamped calculation (ADR
0016), so the example sum yields `None` rather than a value of 100.

The asymmetry is deliberate. For a sequence number, crossing zero is ordinary progress, so treating the wrap as failure
would change the meaning of the sequence. For a saturated volume, the ordinary operator already returns the limiting
value. Returning `Some(100)` again would give the caller no way to detect that the requested increase did not fit.

### What the outer option describes

The `checked` overlay governs the regular form (ADR 0008). It does not put a reporting `Result` inside the method's
`Option`. A value deliberately produced as an `Option` or `Result`, on the other hand, is still a value (ADR 0020):
`Some(None)` can mean the computation succeeded and the conversion returned `None`.

In other words, the method reports whether it could deliver the operation's chosen output, not whether the caller likes
that output. The same separation keeps the method available when a better proof removes the last run-time check. An
optimization cannot require callers to stop handling absence.

Checked operator methods cover the operator's admitted operands. Availability depends on possible failure before
optional proofs, not on how much work a proof removes. `checked_all` extends coverage to infallible operations, not to
disabled operators. A named primitive method and its checked counterpart belong to the same group (ADR 0022).

## Rejected alternatives

- **Proof-dependent return types.** A change in proof budget could change the error handling an expression requires.
- **`try_add` or an inherent `add` alongside `Add`.** The former duplicates the primitive checked vocabulary; the latter
  can make `a.add(b)` and `a + b` select different operations.
- **Checked arithmetic only for `Self`.** Friend operands would require callers to reproduce conversion and validation.
  Another private function per operation would not close that gap.
- **Only a saturating counter increment.** Returning the same value on exhaustion leaves callers to infer whether the
  increment succeeded. `checked_next` reports exhaustion explicitly.

## Consequences

A caller can attempt an operation before replacing a value, without a separate checked assignment. The method discards
the reason for failure. The reporting overlay retains it. Removing primitive method groups does not remove the checked
methods of enabled operators.
