# ADR 0004: Floating-point semantics

- Status: Accepted

## Context

A float wrapper must respect primitive comparisons and rounding. NaN is unordered, the two zeros compare equal but have
distinct signs, and a cast can round or saturate. Integer rules for total order, interval proofs and lossless conversion
do not transfer directly.

## Decision

### Membership and totality

Use the set language of ADR 0002. Ranges, explicit sets and multiples exclude NaN. Complement includes everything
outside the set, so `!{0.5}` admits NaN. Use `is_nan`, not equality with a NaN constant. Reject literals that overflow
to infinity or underflow from nonzero to zero. A divisor must be finite, positive and exactly representable in the
operand type. For example, `0.125` is exactly representable in binary floating point and `0.1` is not.

Require a private value field and a domain excluding NaN of either sign for `Eq`, `Ord` and `Hash`. Diagnose a request
that lacks either guarantee. Compare by ordinary `<` and `>`, treating the remaining case as equal. Hash the bits after
normalizing zero when both signs are possible. Use `Ord`'s selection operations when available. A query may return a
constant only when the field is private and every possible sign and value category agrees.

### Operations

Validate the stored result, not intermediate primitive values. Omit a check only when the operation preserves validity
by construction. For example, a selection normally returns an operand, but a NaN result can have either sign. A
sign-sensitive domain or callback may therefore require revalidation. Integer closure arithmetic cannot justify eliding
checks on rounded results.

Start nonempty sums and products with the first value. An ordinary fold computes on the primitive and validates the
final result once. A reporting fold under `checked` constructs a wrapper at each step and stops at the first failure
(ADR 0008). Empty folds yield `+0.0` and `1.0` respectively, also subject to validation.

Use the same math provider for domain functions and ordinary operations. A declaration that needs math beyond stable
`core` must explicitly allow a standard-library dependency or unstable facilities, independently of constness (ADR
0010).

### Exact conversions and proofs

Checked `f64` to `f32` narrowing preserves NaN as NaN and both infinities; finite values must round-trip. Checked
conversions between integers and floats also require an exact round trip. When the integer maximum can round up, also
require the float to be strictly below the next power of two: `2^63` saturates to `i64::MAX`, which rounds back to
`2^63`. An explicit primitive `Make` friendship can authorize rounding; implicit conversions for comparison and
arithmetic must be exact (ADR 0024).

Publish `FloatKin::DOMAIN` in every mode. Represent ordered values by intervals with exact bit-pattern endpoints and
explicit inclusivity. Track NaN and each signed zero separately. If membership cannot be represented exactly, for
example when only one sign of NaN passes, do not claim an exact form. Trust a source only with the unsafe vouch of ADR
0026.

- **F1.** Same-kind `Within` requires interval containment and permission for every admitted special case. Moving the
  bits needs no rounding.
- **F2.** Apply the same test after exact widening. `f32` values widen to `f64`, preserving signed zeros, infinities and
  the NaN class. Integers are exact through magnitude `2^24` for `f32` or `2^53` for `f64`. Beyond that, require proof
  that every value is a multiple of the spacing at its magnitude and in range.
- **F3.** Do not infer `Within` from float to integer or by narrowing floats. An individual value can pass a checked
  conversion without establishing a guarantee for the source type.
- **F5.** A `typekin` friend may omit individual target checks implied by F1 or F2 (ADR 0025).

## Rejected alternatives

- `total_cmp` orders `-0.0` below `+0.0`; hashing raw bits likewise contradicts equality. Unwrapping a partial
  comparison adds a panic path. Assuming NaN unreachable in unsafe code is unjustified by privacy alone.
- Starting every sum at `-0.0` rejects an empty sum even for a domain admitting positive zero. Treating an ordinary sum
  as a sequence of wrapper additions can reject a valid final result.
- Forwarding primitive constants as wrapper values can violate the domain. Format constants describe the primitive; use
  its own constants and the wrapper's accepted extremes (ADR 0023).
- Excluding all float proofs would also exclude conversions with provable exact containment. Rounded maps, including
  float `Rescale`, require an analysis of rounding at each boundary beyond endpoint comparison.

## Consequences

NaN-capable types retain partial comparison. A wrapper can distinguish zeros in validation even though they compare and
hash alike. Preserving NaN in a conversion promises neither its payload nor its sign.
