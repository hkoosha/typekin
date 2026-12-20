# ADR 0005: Closure proofs for integer operations

- Status: Accepted

## Context

For `Percent(u8)` with `domain = ..=100`, dividing two valid values cannot produce a value above 100. Division by zero
can still fail. Addition, in contrast, can succeed arithmetically and produce `101`. Treating these two kinds of failure
as one either leaves redundant checks or removes necessary ones. A false proof can violate the preconditions of
unchecked arithmetic or storage (ADR 0011).

## Decision

Prove **closure** for a specific operation, right operand, arithmetic policy and domain at every pointer width. For
primitive range `T`, domain `D` and right operands `R`, the obligation is:

> For every `a` in `D` and `b` in `R`, if the operation yields a value `v`, then `v` belongs to `D`.

For same-type operands use `R = D`. For raw or converted friend operands allow all of `T`; for shifts cover every
amount. Model the selected checked, wrapping or saturating behavior. Include wrapping outcomes for plain arithmetic when
overflow checks are disabled. Closure concerns only operations that produce a value. Removing an arithmetic failure
check requires a separate proof (E13–E14). Rust retains responsibility for its own checks (ADR 0009).

Use the accepted domain to omit result validation, retaining a debug assertion. Public closure claims and
`prove = [div, rem, midpoint]` also require the API-domain proof (ADR 0006). A request fails if either proof fails.
Distinguish a concrete counterexample from insufficient evidence: an approximate range extending outside the domain is
not itself a counterexample.

Enable bounded proofs by default for integers. `without = proven` opts out; `with = max_proof_budget` and `prove` allow
more work. Limit the number of operand pairs by widening the operands while keeping the result domain exact. If an exact
form is unavailable or proof work exceeds its limits, retain validation. The `checked` overlay requires explicit failure
handling instead of this optimization (ADR 0008).

A `valid` callback can only narrow the inputs to an overflow proof, but can reject a result inside the declared set. For
an owned `u8` or `i8` value with const validation and no refinement, an explicit `prove` request can instead establish
closure by exhaustive evaluation in `typekin-proof` in every mode. Require success before any construction, including
for each generic instantiation.

Direct structural arguments do not need the arithmetic proof budget. For example, negation preserves a symmetric set,
and `signum` is closed if every possible sign maps to an admitted result. These require proof for the entire validation,
including exceptional results such as either sign of NaN on floats (ADR 0004).

## Evidence

Each rule needs a mathematical justification. Work at one width `n` with `T = [m, M]`, using mathematical integers for
exact results and `n`-bit patterns for bit operations. A hull is an interval containing all possible results. If a bound
or class cannot be represented, weaken the estimate or decline the proof; never truncate it.

### Result bounds

- **E1 — Split.** Dividing an interval at zero into negative and nonnegative parts preserves its union. Removing zero
  from divisor parts loses no result.
- **E2 — Enclosure.** If the operand parts cover the inputs, their pairwise result bounds cover all outputs. Containment
  of every result part in `D` therefore suffices, including when no pair yields a result.
- **E3 — Corners.** On each sign pair, sums, differences, products, quotients and midpoints are monotone in each
  argument with the other fixed. Truncation and the floor or ceiling used for Euclidean division preserve this. Taking
  extrema first in one argument and then the other reduces the bounds to the four corners.
- **E4 — Remainders.** Truncating remainder has the dividend's sign or is zero, with magnitude at most
  `min(|a|, |b| - 1)`. It equals `a` when `|a| < |b|`. Euclidean remainder agrees for nonnegative dividends; otherwise
  it lies in `[0, |b| - 1]` and equals `a + |b|` when `-|b| ≤ a < 0`.
- **E5 — Bitwise bounds.** The sign bits determine the result sign. Among nonnegative values, AND is at most either
  operand, OR at least either, and OR and XOR fit below the next power of two above both. Complementing negative
  operands reduces the other cases to these bounds: `!x = -x - 1` reverses order, De Morgan exchanges AND and OR, and
  complementing one XOR operand complements its result. In a mixed pair AND is bounded above by the nonnegative operand
  and OR below by the negative one.
- **E6 — Right shifts.** `floor(a / 2^s)` increases with `a` and moves monotonically toward zero or `-1` as `s` grows.
  Endpoints suffice. Wrapping reduces amounts modulo `n`; checked shifts yield nothing beyond `n - 1`; for unbounded
  shifts `n` represents every larger amount.
- **E7 — Unary bounds.** Negation and bitwise complement reverse order. Absolute value preserves or reverses it
  according to sign. Integer square root is monotone on nonnegative inputs and yields no result on negatives.
- **E8 — Policy.** Intersect exact hulls with `T` for checked arithmetic; clamp endpoints for saturation. Wrapping
  preserves in-range results. Signed negation, absolute value and division can overflow only to `M + 1`, which maps to
  `m`. For general wraparound, all of `T` is a safe hull; wrapping just the endpoints is not.

### Exact sets and independent obligations

- **E9 — Breakpoints and periods.** Partition at every possible change of each nonperiodic test. A range changes at its
  first member and just past its last. Pull boundaries back through functions: `|x - a| ≥ c` changes at the edges of the
  two tails `x ≤ a - c` and `x ≥ a + c`; `floor(x / k) ≥ c` starts at `kc` for positive `k`; `isqrt(x) ≥ c` starts at
  `c²` for nonnegative `c`. Leading-bit counts change at binary prefixes. Multiples and remainders repeat modulo their
  divisor; divisibility of `floor(x / k)` by `d` repeats modulo `kd`. A trailing zero count of `j < n` means
  `x ≡ 2^j mod 2^(j+1)`; complement gives trailing ones. Isolate exceptional patterns. Boolean combinations are constant
  on each segment within each residue modulo the periods' least common multiple. A test without established breakpoints
  or period supplies no such proof.
- **E10 — Exact sampling.** By E9 one representative decides a whole nonempty segment/residue intersection. Keeping its
  first and last members and stride describes exactly the accepted progression. A source whose field can be written
  directly must instead account for every raw value.
- **E11 — Inclusion.** Check representable bounds, then split each source progression at the common multiple of source
  and target strides. Each resulting progression has a single target residue. A matching target interval covers every
  point from the first unverified member through its end. Advance to the next member beyond it; a gap supplies a
  witness. Only exhaustion proves inclusion, never a work limit. This also justifies `Within` (ADR 0026) and refinement
  (ADR 0006).
- **E12 — Successor.** On `[l, M]`, increment stays in the interval except at `M`, where there is no successor.
- **E13 — No overflow.** If every *exact*, pre-policy hull for `+`, `-` or `*` lies in `T`, E2–E3 exclude overflow for
  every pair. Checked, wrapping and unchecked arithmetic then agree. Closure after wrapping alone cannot establish this
  precondition (ADR 0011, U3).
- **E14 — Exclusion.** Exact nonmembership at each width rules out the exceptional operand: signed `MIN` for negation or
  zero for `NonZero` storage. Additional rejecting callbacks preserve the exclusion.
- **E15 — Unit stride.** Modulo one every value has residue zero, so these pieces are exactly ordinary intervals.

### Congruences and bits

Write a part as an interval with `v ≡ x mod p`. Modulus zero means exactly `x`; modulus one imposes no constraint.

- **E16 — Parts.** Tightening endpoints to the first and last members of the class drops no member. Splitting preserves
  the class, and a singleton is exact.
- **E17 — Addition and subtraction.** For `a = x + ps`, `b = y + qt`, the difference between `a ± b` and `x ± y` is
  divisible by `gcd(p, q)`.
- **E18 — Multiplication.** `ab - xy = pys + qxt + pqst`, a multiple of `gcd(py, qx, pq)`.
- **E19 — Constant factors.** With `b = k` exact, E18 gives modulus `p·|k|` and representative `xk`.
- **E20 — Policy and class.** Unchanged results retain their class. Saturated endpoints are separate exact values.
  Wrapping subtracts multiples of `2^n`, preserving a class whose modulus divides `2^n`; otherwise discard it.
- **E21 — Acceptance.** Apply E11 to the result interval restricted to its class, against the exact domain. A class
  without information must pass for the whole interval.
- **E22 — Known bits.** Within one sign, all patterns share the endpoints' common high prefix. If `2^t` divides the
  modulus, the low `t` bits agree with the residue.
- **E23 — Boolean operations.** Either known zero forces an AND bit clear; either known one forces an OR bit set. The
  opposite outcomes and XOR require both input bits known, by their truth tables.
- **E24 — Shifted bits.** Move known bits by each effective amount, discarding bits shifted out. Fill with zeros except
  for signed right shift, which copies the sign. Retain only facts common to every amount.
- **E25 — Left shifts.** If `a·2^s` always fits, it equals the shift and is monotone in each argument on a sign part.
  Otherwise use all of `T` before applying known bits.
- **E26 — Recovering bounds.** Minimize and maximize unknown bits in numeric order, taking a possible negative sign for
  the lower bound and positive sign for the upper. A known low suffix of length `t` fixes a class modulo `2^t`.
- **E27 — Widening.** Merge nearby operand parts into their interval hull with representative `x` and modulus
  `gcd(p, q, x - y)`. It contains both classes within their original bounds. E21 still checks the exact target, so
  widening can lose a proof but cannot create a false one.

### Exhaustive callback proofs

- **E28 — Exhaustion.** The validation table covers all 256 bit patterns. Pair each accepted left operand with every
  applicable right operand. Shift amounts `0..=8` cover all behaviors by E6 and E24. Compute the operation with enough
  precision for exact 8-bit arithmetic, apply its failure and overflow rules, and check each yielded value against that
  same table. No rejected result means closure for the entire finite relation.
- **E29 — Reuse.** All raw operands include all valid operands. Wrapping outcomes include every successful checked
  outcome of the same operation. A proof for a superset therefore covers these narrower questions, not conversely.

Independent comparisons with Rust arithmetic check the application of the rules over exhaustive small domains and
boundary samples at wider widths. In optimized x86-64 probes, addition on `u32` multiples of four used two instructions
with closure established and ten with result validation. Raw addition used two instructions.

## Rejected alternatives

- Always validating leaves branches the optimizer cannot remove. Assuming validity on every read neither proves closure
  nor explains a public guarantee. Duplicating primitive checks to optimize them away adds another policy.
- Restricting proofs to small integer widths, literal intervals or a fixed interval count discards inexpensive proofs.
  Operand pairs better predict work; widening still handles holes and periodic sets conservatively.
- Treating `prove` as permission to skip a check confuses a request with evidence. Automatically enumerating callbacks
  would make nonclosure a build error even for unrequested operations. A 16-bit pair space already has `2^32` entries.
- Embedding the enumeration engine in every declaration repeats compilation. Putting it in the facet traits would
  exclude inline declarations from sharing it.
- Applying the integer rules to float arithmetic ignores rounding, signed zero and NaN. Testing a sample of operands
  cannot replace a proof for either kind of arithmetic.

## Consequences

Closure proofs can eliminate checks without changing signatures or arithmetic semantics. An inconclusive proof retains
runtime validation unless the caller requires proof. An incorrect proof can admit an invalid value or cause undefined
behavior. Each optimization therefore requires a written justification and independent regression checks.
