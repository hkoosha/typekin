# ADR 0015: Sequence numbers, positions and direction markers

- Status: Accepted

## Context

TCP sequence numbers are positions modulo the size of their wire representation. A larger wire value can precede a
smaller one. Subtracting positions yields a displacement, and the two directions of a connection have independent
sequence spaces. Wrapping arithmetic alone does not define precedence or distinguish these types.

## Decision

Give `circular` a named relation `a.precedes(b)`. Interpret both bit patterns as unsigned values of the field's width
and subtract `a` from `b` modulo the full range. The relation holds exactly when the difference is positive and strictly
less than half the range. On eight bits, 250 precedes 3, but neither 0 nor 128 precedes the other. Equal values also
return false. A `delta` shares the wrapping arithmetic without the precedence relation. Neither supplies linear
ordering.

Layer `point` over `circular` to model positions. Define subtraction between positions and exclude addition and negation
of positions. A declaration can use `produce` to convert the raw difference to a distinct offset. Adding an offset to a
position returns a position and requires a separate Rust operator impl (ADR 0020). An offset can represent a signed
adjustment or an unsigned length.

Use generic parameters as markers, not as the numeric field. For example, `SeqPoint<In>` and `SeqPoint<Out>` share one
declaration but are distinct types. A difference can preserve direction as `SeqOffset<D>`. The field is a private,
concrete primitive so arithmetic, domain and storage are known at expansion and construction does not expose marker
fields.

Represent each type, lifetime or const parameter with a private zero-sized marker in declaration order. Use
`PhantomData<T>` ownership semantics for type parameters, including variance, drop checking and auto traits. Copying or
comparing the number does not require the marker to be copyable or comparable (ADR 0019).

## Rejected alternatives

- **Implement `PartialOrd` with the half-range rule.** On eight bits, 0 precedes 100 and 100 precedes 200, yet 0 does
  not precede 200. This violates transitivity. `Wrapping<u32>` orders the wire values numerically, which does not
  represent modular precedence.
- **A switch to remove `precedes` or a generic restricted profile.** These describe omissions rather than the distinct
  roles of a displacement and a position.
- **One type for both directions with friend restrictions.** Capabilities distinguish types, not two values of the same
  type. Separate concrete declarations distinguish them but duplicate the algebra.
- **A function-return phantom such as `PhantomData<fn() -> T>`.** It breaks the intended dependence of the wrapper's
  `Send` and `Sync` on its marker.

## Consequences

The compiler rejects operations between incompatible direction markers. The markers occupy no storage. All
instantiations share one arithmetic policy. The caller must keep live sequence numbers within a half-range window and
use protocol state to determine the order of subtraction for two positions in the same direction.
