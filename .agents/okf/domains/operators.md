---
type: domain
title: "Operator generation"
description: "Slots, assignments, produce, computation, construction and placement."
sources:
  - resource: "typekin integral configuration, compute, operator and proof emitters; ADRs 0020 and 0021"
---
# Operator generation

## Slots and result types

- Resolve each enabled operator's slots from the root declaration (ADR 0020). All operands share its arithmetic and
  `produce`. Arithmetic and bitwise slots take the enabled same-type operand and the `Math` or `Bit` friends respectively,
  including the primitive only where eligible. Shifts take a raw `u32` count. No friend enables a missing operator.
- The wrapper crate owns the standard operator impls. Inline binary arithmetic and bitwise impls name each right-hand
  type and forward to its `{Op}Rhs` impl. Facet dispatch uses one covered impl per operator and likewise for assignment:
  `facet_operand_sets` in `integral/friend.rs` keys local eligibility on the complete wrapper (`W<D>`, not `D`) and
  implies dispatch through its supertraits. A shared capability alone is not an eligibility bound. Keep shifts, unary
  operators and `Rel` comparisons concrete. A caller's `Sub<Other<D>> for W<D>` can then coexist with generated
  subtraction. Open families such as `Sub<E> where E: Extra` may need concrete inline dispatch (`without = external`).
- A caller-defined operand with its own arithmetic or output (`point ± offset` beside generated `point - point`,
  `Current * Voltage = Power`) needs a hand-written impl, including its own widening, validation through `make` or
  `try_make`, checked method and assignment where applicable. There is no per-operand configuration.
- Assignment replaces the left value with the corresponding operator result. Generate it only beside a generated binary
  operator, with the same operands and constness and a `Self` output. `without = assign` removes the family; explicit
  `with = assign` requires an eligible operator and is incompatible with `checked`.
- `produce = callback(_) -> Type` calls the callback once on the operation's raw result (`fn(Raw) -> Type`), computed
  with the slot's arithmetic but never validated as `Self`: a point's difference is not a position, so only the target
  validates. Under `checked` it fails only where there is no result. `produce = P`, the wrapper's own primitive, outputs
  that raw result without a callback (a different primitive is an error); no overlay defaults to it. A non-`Self` output
  disables incompatible assignment operators.
- Signed integers and floats have `Neg` by default where the overlay permits it. Integer `Neg` follows the overlay's
  arithmetic (primitive, wrapping, checked or saturating). Unsigned integers and bitflag value types have no `Neg`;
  flag complement uses `Not`.

## Checked operator methods

- `Maker::has_checked_form` requires an enabled operator with an operand slot, including a unary slot. Include the method
  when at least one slot can panic or needs result validation before optional proofs, or under `with = checked_all`.
  Cover all generated operands with the operator's constness. Do not generate checked assignments or let a disabled
  primitive method group remove an operator's checked form. `checked_next` belongs to `counter`, not `Add`.
- Return `Option<T>` for the successful output `T` under either reporting policy (ADR 0021). Check arithmetic before
  conversion; missing results and invalid `Self` values give `None`. Primitive and sequential integer arithmetic use
  checked operations; wrapping still wraps but guards division and remainder by zero. For saturation see
  [saturation and clamping](overlays.md#saturation-and-clamping). A callback's own `Option` or `Result` stays inside
  `Some`, unlike the reporting overlay's `Result`. Shared checked methods require their trait in scope; operator syntax
  does not.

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
