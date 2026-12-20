# ADR 0014: Composing numeric overlays

- Status: Accepted

## Context

A sequence number wraps but has no linear order. A position on that sequence can be subtracted from another position but
not added to it. Naming every such combination separately would multiply both macros and rules for how their options
interact.

## Decision

Resolve `overlay = [a, b]` from left to right over the family's defaults. For each setting independently, an overlay can
set a value, turn a feature on or off, or leave the lower layer alone. The last explicit choice for that setting wins.
An overlay's optional body, as in `overlay = limit { with = try_into }`, adjusts its own layer. The declaration's `with`
and `without` apply last, regardless of where they appear in the attribute.

Each layer can affect three aspects of the declaration:

- **Arithmetic.** `int` uses primitive arithmetic, `wrapping` wraps but retains linear order, and `sequential` checks
  overflow on every addition, subtraction and negation. Circular arithmetic wraps without linear order (ADR 0015).
  Saturation stops at the domain bounds (ADR 0016). Arithmetic does not dictate storage.
- **Available operations.** Overlays alone select operators, mapping, counter operations, clamping constructors and
  range iteration. A role can restrict the surface without choosing arithmetic. A `point` restricts addition, a `limit`
  is for comparison rather than calculation, and a `nominal` identifier needs identity rather than magnitude. The
  primitive's implicit arithmetic, bitwise and comparison capabilities are also a layer setting. A declared friend can
  add operands only to enabled operators (ADR 0024). Trait and method groups remain adjustable under ADR 0022.
- **Failure reporting.** `checked` selects reporting independently of arithmetic (ADR 0008). For example, `sequential`
  requires overflow detection but does not by itself require a `Result`.

The `step` modifier requests range iteration without selecting arithmetic (ADR 0019).

For example, `[circular, point]` keeps wrapping subtraction and `precedes` but drops addition and negation.
`[point, circular]` restores circular addition and negation. `[nominal, int]` restores operators and ordering but not
the conversions and formatting that `int` leaves alone.

A `counter` selects checked arithmetic and replaces general arithmetic with unit steps. `FIRST` must be the known least
accepted value at each pointer width. `next` always checks addition of one, even beside another arithmetic overlay, then
requires an accepted result. It never skips a hole. On failure, `saturating_next` returns the original value and
`checked_next` returns `None`. `[counter, sequential]` combines these operations with sequential arithmetic. Validation
of a successful increment is redundant when the accepted interval reaches the primitive maximum: every value above a
valid starting point up to that maximum is also valid (ADR 0005).

Reject duplicate overlays. Check incompatibilities on the resolved type, pointing to the later conflicting choice.
Circular values cannot support linear ordering, a counter or `Step`. They retain representation conversions: writing a
sequence number to the wire does not impose an order.

## Rejected alternatives

- **Pick one profile or replace the whole profile at each layer.** A point would lose the arithmetic of the space it
  belongs to. Conversely, presets that can only remove operators make it impossible to restore a coherent set.
- **Expose individual operator switches.** Each role would need separate rules to prevent contradictory requests such as
  restoring arbitrary addition on a counter.
- **Treat an empty list as `int`.** Inheriting defaults is different from actively selecting integer behavior. A nested
  bitflag value accepts family defaults, not an explicit arithmetic overlay.
- **A separate entry point for each modifier or combination.** Reporting and iteration compose with other roles; neither
  needs a parallel family of macros.

## Consequences

Order matters only for shared settings. A fixed-overlay macro such as `#[typekin::counter]` names one choice and rejects
a second `overlay`. Use the family macro for combinations, such as `integral(overlay = [counter, checked])`. A `point`
takes its numeric family from the field, so the same role also applies to floating-point positions.
