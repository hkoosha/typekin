# ADR 0020: Numeric operations, operands and outputs

- Status: Accepted

## Context

An operator can accept the wrapper, its primitive and several friend types. The same calculation can appear in operator
syntax, a checked method or an assignment. These forms must agree about valid operands and values without claiming every
possible right-hand type. In particular, a caller must be able to add an operation whose result has another unit.

## Decision

### One policy per declaration

Separate the operation, its operands, raw computation, result construction and public form. Resolve the arithmetic and
output policy once for the wrapper. Apply them to every generated operand of each selected operator. Arithmetic and
bitwise operations admit the enabled same-type operands and the corresponding `Math` or `Bit` friends (ADR 0024). Shifts
take a `u32` count, as primitive checked shifts do. A capability cannot create an operator excluded by the overlays (ADR
0014).

Keep three facts distinct: a calculation may produce no number, a number may fail validation, and the computation itself
may panic. The public form determines how to surface failure (ADR 0021). A result of type `Self` goes through the same
validation and storage boundary as construction. A proof can discharge a check only for the operands and computation it
covers (ADR 0005). A proof about two wrapper values says nothing about an unrestricted primitive operand. Neither
sharing a method body nor changing expansion mode can broaden that proof.

`Self` is the default output. `produce = P` returns the raw result when `P` is the wrapper's own primitive.
`produce = convert(_) -> T` instead calls `convert` once with the raw result. Neither first constructs a `Self`: only
the target decides whether the result belongs to it. For positions in `0..144` stored as `i32`, `10 - 50` is a valid
displacement of −40 even though it is not a position. If arithmetic produces no result, there is nothing to convert.
Changing the output does not widen the computation.

Generate assignment beside a binary operator only for its admitted operands, with the same constness and a `Self`
result. Assignment applies that operator and replaces the left value. `without = assign` removes the whole family. An
explicit request requires an eligible operator and cannot coexist with `checked` (ADR 0008). A caller-written operator
never implicitly grants an assignment.

### Leave room for caller impls

Keep the standard operator impls in the wrapper's crate. Inline dispatch uses concrete impls per right-hand type. Facet
dispatch uses one **covered** impl per binary arithmetic or bitwise operator and likewise for its assignment. A local
eligibility bound admits just the selected operands and implies their dispatch; merely satisfying a shared capability is
not sufficient. Comparisons with `Rel` friends, shifts and unary operators remain concrete.

Key eligibility by the complete wrapper, not a bare generic parameter. For `W<D>` and `Other<D>`, a downstream crate can
own `D` without owning either enclosing type. It cannot thereby add the eligibility relation between those types. This
is what lets a caller add `Sub<Other<D>> for W<D>` beside the generated impl. Hiding a trait name alone is not a
coherence argument.

## Evidence

Compiler probes admit `Sub<Other<D>>` but reject a competing open `Sub<E>` for `E: Extra` beside a covered impl, even on
a non-generic wrapper. Concrete inline impls admit such a family when the generated operands do not satisfy its bounds.
The tradeoff is expansion size: for an ordinary `u32` wrapper with two operands, covering binary operators and
assignments reduces the number of standard operator impls from 37 to 21. Adding friends does not multiply those covered
impls.

## Rejected alternatives

- **Blanket operators or comparisons over a capability or bare marker.** A downstream owner of the marker can make an
  impl overlap. Separate blanket impls for sets of capabilities also overlap if they share an operator. A public
  dispatch extension trait would expose machinery without solving coherence.
- **Per-operand overlays or `produce` settings.** A second configuration system needs conflict rules but still computes
  in the left primitive. With `Current(u16)` and `Voltage(u16)`, `300 * 300` overflows before any output conversion can
  recover 90000. A Rust impl can widen both operands before multiplying and then construct `Power` through its own
  validated API.
- **Validate as `Self` before conversion or default points to primitive output.** The former rejects legitimate
  differences; the latter cannot fix an unsigned subtraction that underflows.
- **Independent assignment switches.** They admit updates with no corresponding operation. A single opt-out still lets a
  type support rebuilding values but not updating them in place.

## Consequences

Use a hand-written impl for an unclaimed operand that needs different arithmetic or an output of its own, such as
`point + offset -> point` beside generated `point - point -> offset`. The caller owns its checked form and validation.
For open operand families that conflict with facet dispatch, `without = external` selects concrete inline impls (ADR
0041).
