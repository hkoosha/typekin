# ADR 0004: Floating-point semantics

- Status: Accepted

## Context

`-0.0` and `+0.0` compare equal, yet a domain can admit just one sign. NaN does not even compare equal to itself. A
numeric interval alone therefore cannot say which values a float-backed type accepts, whether equality is reflexive, or
whether a conversion preserves membership.

## Decision

### Membership is finer than equality

A caller comparing two measurements expects the primitive's answer. A validator, however, can distinguish zero
approached from opposite directions: the reciprocal of `-0.0` is negative infinity, not positive infinity, and `atan2`
and complex branch cuts read the same sign. `ieee_float` keeps the primitive's `==` and the sign it stores, and a domain
may admit one zero alone.

`Eq` promises more than `==`: the values it equates are interchangeable, and `Hash` and `Ord` build sets and maps on
that promise. Two valid zeros compare equal yet have different reciprocals, so an `ieee_float` whose domain admits both
has `PartialEq` and `PartialOrd` only. A domain that admits at most one zero holds no such pair.

A type that needs keys chooses which equality to give up. `normalized_float` writes `-0.0` as `+0.0`, so the zeros
become one value and primitive equality is bitwise equality. Its domain must then admit both zeros or neither:
validating a value before normalization has to decide as validating it after, and a proof about the written value has to
hold for the stored one. `total_float` keeps every bit pattern and orders by `total_cmp`, so the zeros are two keys and
primitive equality no longer applies. Each entry point has one equality that `PartialEq`, `Eq`, `Hash` and `Ord` share.

NaN poses the opposite problem. It is unequal even to itself. Ranges, explicit numeric sets and multiples exclude it,
but a complement is taken in the whole primitive type. Thus `!{0.5}` admits NaN even though its only written member is
finite. Testing that no NaN literal occurs in a declaration would prove nothing. Only a domain that excludes NaN and a
field closed to direct writes let the type promise reflexive equality and a total order. That is also the boundary for
hashing, and the reason `normalized_float` intersects every domain with `!is_nan`.

### The operation determines when a value exists

A real-number identity is not a closure proof for a float. Rounding can put a result on an excluded endpoint; even the
minimum of two NaNs can have a sign the domain excludes. Validation concerns the value actually produced at the declared
precision. A domain function and the corresponding ordinary operation therefore use the same math provider.

For example, summing `0.8`, `0.8` and `-0.8` in a domain bounded by `-1` and `1` produces an admissible final value but
an inadmissible partial sum. An ordinary sum is one computation on primitives followed by construction. A reporting fold
instead promises to report the first failed step (ADR 0008); it cannot let cancellation conceal that step. A nonempty
sum or product starts with its first operand, so no artificial seed changes the sign of a lone zero. The empty cases use
`+0.0` and `1.0`, subject to validation. A negative-zero seed would reject an empty sum even for a domain admitting
positive zero alone.

### Exactness of a value and of a whole source type

A checked conversion asks whether this value survives the conversion. A round trip alone can give false evidence: `2^63`
saturates to `i64::MAX`, which rounds back to `2^63`. The original also has to lie within the integer range. Narrowing a
float preserves infinities and the NaN class; finite values have to round-trip. A primitive `Make` friend can explicitly
permit rounding, but allowing it for comparison could make distinct integers compare equal to the same float.

A `Within` conversion has no per-value failure channel. It needs the stronger fact that **every** source value converts
exactly and lands in the target set (ADR 0026). For equal precisions this means comparing intervals and separately
accounting for NaN and each signed zero **(F1)**. Widening from `f32` to `f64` is exact **(F2)**. For integers, even
above `2^24`, where consecutive integers stop being representable in `f32`, every even integer up to `2^25` is still
exact. A proof about spacing can therefore succeed where a proof about endpoints alone cannot.

A checked cast of a particular `f64` to `f32` can succeed without establishing such a guarantee. Typekin offers no
`Within` relation for narrowing or float-to-integer casts **(F3)**. Partial use of source evidence has the same limit
**(F5)**: after rounding, a fact about the source need not hold for the value being validated (ADR 0025).

## Rejected alternatives

- **`Eq` with a zero-canonicalizing hash on a type holding both zeros.** Hashing `(x + 0.0).to_bits()` keeps `Hash`
  consistent with `==`, but `Eq` still equates values that `recip` tells apart, and a set keeps whichever zero arrived
  first.
- **Normalizing in `ieee_float`.** It discards the sign that the reciprocal, `atan2` and a one-zero domain read.
  Normalizing is the separate `normalized_float`.
- **`total_cmp` and raw-bit hashing in `ieee_float`.** Both distinguish zeros that primitive equality identifies, which
  changes what a comparison means. `total_float` opts into them.
- **An unwrapped partial comparison or an unsafe assumption that NaN is unreachable.** The former adds a panic path;
  field privacy alone cannot justify the latter.
- **A `-0.0` seed or repeated additions of the type.** A positive-zero-only domain can reject an empty sum with that
  seed. Intermediate sums can leave a domain even when the final result is valid.
- **Primitive constants as values of the type.** A property of the float format need not be an accepted value.
- **No float proofs, or proofs for rounded maps such as float `Rescale`.** The former discards exact containment; the
  latter need rounding analysis at each boundary, not just interval inclusion.

## Consequences

A NaN-capable type retains partial comparison, and so does an `ieee_float` admitting both zeros, which includes every
range around zero; such a type becomes a key through `normalized_float` or `total_float`. `normalized_float` costs one
floating-point addition per write. A domain that admits just one sign of NaN can validate values but cannot publish that
restriction as an exact interval form. A successful conversion of NaN promises neither its payload nor its sign.
