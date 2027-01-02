---
type: domain
title: "Closure proofs"
description: "Soundness, evidence, budgets, enumeration and structural shortcuts."
sources:
  - resource: "typekin domain closure engine, integral proof emission and t_domain_prover; ADR 0005"
---
# Closure proofs

## Interval proofs

- Closure proofs (`domain::int_closure`) decide at expansion time that an operation on valid operands always yields a valid
  result, at every pointer width. Only integer domains with an exact form at every width (`closure_form`: plain
  intervals, holes, lenses, and periodic atoms such as `mul`), without callbacks, qualify; results carry a
  congruence (`+`, `-`, `*`) and known bits (`&`, `|`, `^`, `>>`, `<<`) beside their interval (E16–E26 below). Every
  proof step needs written evidence (`EVIDENCE` rows by `Rule`, which a unit test shows complete). The part `proven` is
  on by default for every integer; a proof evaluates at most `DEFAULT_WORK` (64) operand part pairs per width, or
  `MAX_WORK` (256) with `overlay = max_proof_budget`, widening larger operands by merging their nearest
  parts (E27) and checking results against the exact domain; a form of more than `MAX_PIECES` pieces gets no proof.
  An operation without a proof keeps its check (`slot_proven`, `core_fwd_closed`). A saturating operator is always
  closed: its result is clamped to the domain.
  `Neg`/`abs`'s structural proofs don't depend on `proven`. Proven results construct through `make_proven`, which skips
  validation in release builds, and a proof also removes
  checks the domain makes impossible (`check_free`: `sequential`'s overflow tests and its `Neg` test), so a wrong proof
  stores an invalid value, or reaches undefined behavior where the type may use `unsafe`: keep proofs sound
  over-approximations, keep the exhaustive `u8`/`i8` soundness tests and the prover verification of
  `src/ztests/unit/t_domain_prover.rs` (every domain of one and two intervals of narrow types against a reference
  evaluator on Rust's own arithmetic, sampled wide types; ADR 0005), and keep `make_proven`'s `debug_assert!`. A proof for
  same-type operands applies only to the same-type impls. Proven items carry a generated "Cannot fail validation" doc
  line.

## Enumeration over callbacks

- For a domain with callbacks the compiler answers instead, by trying every value (E28–E29 below). There is no key for
  it and it never fails a build. `Maker::enumerable` decides whether a type qualifies: an integer that owns its value
  field, at least one callback, validation in constants (`validation_konst`), no `checked` overlay, the part `proven`,
  and at most 256 candidates at every pointer width (`Maker::enumeration_candidates`): the members of the domain's set
  without its callbacks (`ValidationCfg::set_form`), or else every value of the primitive, which only `u8` and `i8` have
  few enough of. A right-hand side of any primitive value (`Operand::Every`) is tried on `u8` and `i8` only
  (`Maker::enumerates`); for two values of the type the question is always `Operand::Valid`.
- The answer to every question is one `Closed`: `Proven` (at expansion), `Asked(question)` (the compiler decides), or
  `Unknown`. Operator slots, checked forms and forwards all read it. An asked operation counts as one that can fail: no
  "Cannot fail validation" line, but `#[track_caller]` and the translation of a fallible one. Only its constructor
  differs (`Maker::helper_path`): `or_panic_unless_closed::<Q>`, `result_or_panic_unless_closed::<Q>` or
  `make_unless_closed::<Q>`, which call `proven` if `closed::<Q>()` is true and the ordinary constructor otherwise. `Q` is
  `Question::code`. Such an operation has its own body in the facet traits, as a proven one has.
- `closed` and `valid_values` hold their constants in inline `const` blocks of generic functions. Keep it so: rustc
  evaluates a plain constant in every build, but these only for the instances a program uses, and never for
  `cargo check`.
- The engine is `typekin-proof`'s `v1::internal::closure`: `closed_bytes` is the loop for two values of an 8-bit type,
  `closed_any` covers everything else. Constants pay for every call and branch, so measure a change with
  `cargo build`, and check that `long_running_const_eval` stays silent for 256 values of a `u64`. Keep the verification
  in `typekin-proof`'s `src/v1/ztests/unit/t_closure.rs` (both loops against Rust's own arithmetic on every 8-bit operand
  and sampled wide ones) and in `t_domain_prover.rs` (`enumeration`: candidate lists against form members).

## Negation and absolute value

- `Neg` and `abs` skip validation only when the resolved domain proves the result valid: symmetric atoms for `Neg`, and
  additionally non-negative intervals and positive predicates for `abs`, with no callbacks and the generated
  `or_panic`. The proof is structural per atom and must stay conservative.

Check the [numeric domain](numeric-domains.md#published-and-accepted-values), the [operator implementation](operators.md) and the [safety policy](../governance/proof-safety.md).

## Soundness arguments

The E numbers identify the obligations used in `src/domain/int_closure.rs`, its callers and the proof sweeps. They
support the distinction between closure and arithmetic safety in ADR 0005. Preserve those identifiers when adding
evidence. A structural shortcut needs a proof for the entire validation, including callbacks and, for float
operations, exceptional values such as NaN.

At each pointer width `n`, let `T = [m, M]` be the raw range and `D` the validation domain under consideration.
For same-type operands the right operand ranges over `D`; for raw and converted friend operands allow all of `T`;
for shifts account for every amount. Include wrapping outcomes for primitive arithmetic with overflow checks off.
Use mathematical integers for exact results and `n`-bit patterns for bit operations. A hull is an interval containing
all possible results. If a bound or class cannot be represented, weaken the estimate or decline the proof; never
truncate it.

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
  witness. Only exhaustion proves inclusion, never a work limit. This also justifies `Within` (ADR 0026).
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

- **E28 — Exhaustion.** The candidates include every value the type can hold: the members of the exact form of the
  domain's set (E10), whose callbacks only narrow it, or every bit pattern of the primitive. Keeping the candidates
  that validation accepts yields exactly the valid values. Pair each valid left operand with every applicable right
  operand: the valid values, all 256 patterns of an 8-bit primitive, or the shift amounts `0..=n`, which cover all
  behaviors by E6 and E24. Where the operation is commutative and both operands are valid values, one order of each pair
  suffices. Compute the operation with enough precision for exact `n`-bit arithmetic, apply its failure and overflow
  rules, and check each yielded value against the valid values. No rejected result means closure for the entire finite
  relation. If every pattern of an 8-bit primitive is valid, every result is.
- **E29 — Scope.** The answer covers the asked operand, overflow policy and pointer width only. It says nothing about
  whether the arithmetic can fail: overflow and division checks stay unless E13 or E14 removes them.
