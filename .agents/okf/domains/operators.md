---
type: domain
title: "Operator generation"
description: "Slots, assignments, produce, computation, construction and placement."
sources:
  - resource: "typekin integral configuration, compute, operator and proof emitters; ADR 0020"
---
# Operator generation

## Slots and result types

- One root configuration builds every operator's slots (ADR 0020): its `produce` and its overlay's arithmetic apply to
  every right-hand side (the wrapper, its own primitive, every friend holding the slot's capability). Each right-hand
  type gets a concrete `{Op}<Rhs>`, and where the output is `Self` and the `assign` flag is on a concrete
  `{Op}Assign<Rhs>`, both forwarding to its `{Op}Rhs` impl; never a blanket impl over a parameter, so a caller's own
  `{Op}<Other>` compiles beside them, also on a generic wrapper (ADR 0020). A right-hand type with an output or an
  arithmetic of its own (`point ± offset` beside a generated `point - point`, `Current * Voltage = Power`) is the
  caller's hand-written impl, which builds through `make`/`try_make`; there is no per-right-hand-side configuration. An
  assignment exists only beside its operator (`math_*`), and `without = assign` removes every one (ADR 0020); an
  explicit `with = assign` needs a `Self` output, a level that may panic, and an operator to stand beside. An assignment
  is `const` exactly when its operator is.
- `produce = callback(_) -> Type` calls the callback once on the operation's raw result (`fn(Raw) -> Type`), computed
  with the slot's arithmetic but never validated as `Self`: a point's difference is not a position, so only the target
  validates. Under `checked` it fails only where there is no result. `produce = P`, the wrapper's own primitive, outputs
  that raw result without a callback (a different primitive is an error); no overlay defaults to it. A non-`Self` output
  disables incompatible assignment operators.
- Signed integers and floats get `Neg` by default except under `point`; integer `Neg` follows the overlay's arithmetic
  (primitive, wrapping, or checked). Unsigned integers and bitflag value types (the complement of a set of flags is
  `Not`) have none.

## Five stages and placement

- Every generated operation passes through five stages, each with one owner (ADR 0020): the operation is a row
  (`OpSpec`, `CoreFwd`) or an ingress constructor; its right-hand side is a `Slot` of the wrapper's `Slots` (`RhsKind`,
  arithmetic, `produce`), built once from the root; `Maker::compute(row)` alone writes the computation (overlay
  arithmetic, `checked`, `Step`, a forward's call, a fold) and says whether it can fail or panic (`Body`); construction
  goes through `Maker::construction`, and a computed result through `Maker::constructor`, whose `Constructor` names why
  the value is valid (validated and panicking, reporting, unvalidated, proven, or built directly); and
  `integral::cfg::translate(fails, panic_at, fixed_output)` alone decides whether a form exists and whether a failure is
  passed on or panics. Where a body lives is a `Placement` (`Inline`, `FacetDefault`, `FacetOverride`), decided once
  per operator slot by `Maker::slot_plan` (a `SlotPlan` with its `SlotProofs`, memoized per `Maker`), per forward row by
  `Maker::forward_placement`, and for the counter by `Maker::counter_placement`; the inline impls, the facet crate's markers
  and overrides, and the checked forms read it. Do not branch on `checked` (`panic_at`) or a proof in an emitter; read
  the slot plan, the `Body`, the `Constructor`, and the `Translation`.

See [overlay behavior](overlays.md), [friend RHS capabilities](friends.md), [closure proofs](closure.md) and [facet dispatch](facets.md).
