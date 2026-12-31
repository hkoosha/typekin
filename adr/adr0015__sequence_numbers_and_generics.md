# ADR 0015: Sequence numbers, positions and direction markers

- Status: Accepted

## Context

In an eight-bit sequence space, number 3 can follow 250 by nine positions. Subtracting two positions measures a
displacement, not another position. TCP also has independent sequence spaces for the two directions of a connection.
Wrapping an integer expresses none of these distinctions by itself.

## Decision

### Which way around the circle?

The [TCP sequence-number example](https://noahkawaguchi.com/blog/typenet-post-1/) illustrates why primitive order gives
the wrong answer. From 250 to 3 there are nine forward steps; from 3 to 250 there are 247. Interpreting the shorter
displacement as the intended direction works locally, but it does not produce a global first element.

Modular precedence is a named relation, not an ordering trait. For an `n`-bit `circular` value, `a.precedes(b)` holds
exactly when the unsigned distance `(b − a) mod 2ⁿ` is positive and less than half the range, regardless of the
primitive's signedness. Equal positions have no direction. Positions exactly half a range apart, such as 0 and 128 on
eight bits, have two equally short directions, so neither precedes the other.

This is more than a tie-breaking problem. On eight bits, 0 precedes 100 and 100 precedes 200, yet 200 precedes 0.
Reporting the halfway case as incomparable would not repair transitivity, so even `PartialOrd` would be a false promise.

### What the subtraction measures

The nine steps are meaningful in either direction of a connection, but only relative to the position they started from.
Calling them a distance would lose the possibility of a negative adjustment; calling them another position would allow
subtracting a position from an offset.

Positions and displacements have different operations. A `point` over `circular` retains precedence and subtraction but
has no sum or negation of positions. A `delta` wraps without precedence. Neither has linear order. The difference of two
positions can have a distinct result type through `produce`, for example `SeqPoint<D> - SeqPoint<D>` yielding
`SeqOffset<D>`. An offset may be a signed adjustment or an unsigned length. Adding it to a position returns a position,
a different contract from position subtraction and therefore a separate Rust operator implementation (ADR 0020).

Finally, the same packet can carry a sequence number for one stream and an acknowledgement for the other. The arithmetic
is identical, so neither the bit width nor the choice between point and offset can catch a comparison across streams.

Generic parameters distinguish sequence spaces without changing the arithmetic. `SeqPoint<In>` and `SeqPoint<Out>` are
distinct types over the same private, concrete primitive, so its range and storage are known independently of the
direction. Type, lifetime and const parameters carry identity without runtime state. Type markers have ownership
semantics for drop checking and auto traits, but the number's value operations do not depend on the marker's ability to
copy or compare (ADR 0019).

A type parameter can also decide which numbers are valid, because a domain function can read a constant from it.
`Src<for<'a> fn(&'a ())>` may accept 0 while `Src<fn(&'static ())>` rejects it. Rust lets the first function type stand
in for the second, and a marker that merely contains the parameter would extend this to the number. A 0 would become a
value of the second type without a check, although that type vouches for its domain (ADR 0026). Type markers are
therefore invariant: a value belongs to exactly the type it was checked for. Lifetime parameters keep their ordinary
variance, because a constant cannot differ between two lifetimes.

## Rejected alternatives

- **Half-range `PartialOrd` or numeric order on `Wrapping<u32>`.** On eight bits, 0 precedes 100 and 100 precedes 200,
  yet 0 does not precede 200. This violates transitivity. Numeric order is transitive but wrong across wraparound.
- **A switch suppressing `precedes` or a generic restricted profile.** An omission does not distinguish a displacement
  from a position or say which operations have meaning for each.
- **One type with friendship restrictions, or two concrete declarations.** Capabilities cannot distinguish two values of
  the same type. Separate declarations duplicate the algebra for the two directions.
- **A function-return marker such as `PhantomData<fn() -> T>`.** The type could be `Send` and `Sync` even when its
  marker is neither.
- **A marker that only contains the parameter, `PhantomData<T>`.** It follows subtyping, so a value could change its
  type without validation. An invariant marker also rejects harmless conversions, such as `Tagged<&'static str>` to
  `Tagged<&'a str>`, but the declaration cannot tell which conversions are harmless.

## Consequences

Direction mismatches are type errors, but reversing a subtraction within one direction is not. Protocol state still
determines which operand comes first and whether the live positions fit within a half-range window.
