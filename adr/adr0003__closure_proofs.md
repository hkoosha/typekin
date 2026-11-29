# ADR 0003: Closure proofs at expansion time, and the `proven` default

- Status: Accepted (implemented)
- Date: 2026-11-04
- Related: `src/zz_domain_closure.rs`, `src/integral_proof.rs`,
  `src/integral_cfg.rs` (`settle_proven`), `src/integral_items.rs` (`_proven`
  helpers), `../src/unit`, `examples/my_proven.rs`, README "The Catch", ADR 0013
  (pointer widths), ADR 0024 (`Within`, cross-type proofs)

## Context

`Percent(u8)` with `domain = ..=100`: `Percent / Percent`, `%` and `midpoint`
can never leave the domain, yet the asm still had a redundant
`cmpb $101 … panic_fmt`. LLVM folds simple ranges but "cannot see a general
`domain`" (556c009 §1.4). Something has to know that the result is in range.

## Decision

- typekin proves closure itself at expansion time: interval arithmetic over the
  resolved domain (`zz_domain_closure.rs`). A proven operation calls a `_proven`
  helper that skips validation and documents it.
- `_proven` keeps
  `::core::debug_assert!(validation, "typekin closure proof violated")` and
  builds through the normal storage path. Free in release.
- Overflow policy per operation (`closure_policy`): checked profiles and
  `checked_*`/`strict_*` → `Checked`; `saturating_*` → `Saturating`; plain
  `+ - *` (may panic in debug or wrap in release), `wrapping_*`, bitwise ops and
  `!` → `Wrapping`, so the proof covers the wrapped results too. This is why
  `Percent + Percent` is never proven under the `int` profile.
- A proof must hold at **every pointer width**, and is made
  **per right-hand side**: `Rhs::SameDomain` vs `Rhs::Full` (raw/friend).
  `Port | Port` is proven, `Port | u16` is not (README:243).
- Scope: integer wrappers only ("closure proofs support integer wrappers only"),
  domains that are unions of plain intervals, at most 16 intervals per operand
  (`MAX_INTERVALS`); above that, no proof. Opaque atoms (`!=`, `%` /`mul`,
  lenses), `valid` callbacks and `with = non_zero` (adds an opaque `!= 0`; write
  `1..` instead) block proofs. Not proven: `<<` (`Shl` has no `ClosureOp`;
  `Shr`/`UnboundedShr` do), `pow`, `ilog*`.
- Value sets (ADR 0033, 2026-11-09): the proof reads the domain as an
  `IntervalSet` (sorted, disjoint, inclusive) per `Width`, over `IntTy` bounds
  shared with `Within`. Eligibility stayed unchanged then: a domain that is not
  a union of plain intervals on the value (`..=10 & !{5}`, lens atoms) was
  ineligible even where its exact value set is such a union. The amendment
  "Wider eligibility" (2026-11-29) feeds the proof that exact set where its form
  has modulus 1 (E15).
- `prove = [...]` is a checked requirement (called "a checked contract" until
  2026-11-28): it fails expansion with a counterexample and names a blocking
  atom. It **only checks**: emission never consults it, so `prove` cannot change
  which `_proven` paths exist.
- Proven items carry the doc line "Cannot fail validation: every result lies in
  the domain `…` at every pointer width (proven by typekin at expansion)", with
  the domain as written. Reason: "Infallibility is caller-visible API" (DB5).
- (Superseded by the 2026-11-28 amendment's budget: proofs are now on at every
  width.) The `proven` flag defaulted **on only for `u8`/`i8`**; wider integers
  opted in with `with = proven`; `prove` implies it; `prove` with
  `without = proven` is an error (`settle_proven`, commit `5d14cb7`). This was
  the user's decision; **no reason recorded**. Measured facts nearby: exhaustive
  const evaluation of 2^20 values trips the deny-by-default
  `long_running_const_eval` lint after 2.35 s, while 65,536 values check in 0.22
  s (`arena/fin/PLAN_WITHIN.md` §1.2, measured for `Within`'s rustc-side
  enumeration, not for these interval proofs), and the soundness sweeps against
  Rust's own operations are exhaustive only for `u8` and `i8` (boundary samples
  for `u128`/`i128`, `t_domain_closure.rs:872`). [INFERENCE] The default follows
  the width where soundness is exhaustively tested.

## Rejected alternatives

- **`core::hint::assert_unchecked(valid(raw))` on every field read**, letting
  LLVM find closure. Lost to "generated `unsafe` on every access, possible
  pessimization of unrelated code, and correctness invisible to typekin's tests"
  (556c009 §5). Same idea was already rejected for float `raw()` hints (unsound
  with safe in-module construction).
- **Always validating** (no proofs). Leaves the measured redundant
  compare-and-panic on operations that cannot fail.
- **Dropping the check entirely on proven paths.** Kept `debug_assert!` as a
  "safety net for analyzer bugs, as std debug-checks unchecked preconditions;
  free in release" (DB2). The 2026-11-04 text said that with `NonZero` storage a
  wrong proof reaches `new_unchecked`, i.e. UB, and held proof code "to the same
  bar as the zero probe". Corrected 2026-11-28: generated code builds `NonZero`
  storage with `NonZeroX::new` (`storage_expression`, `src/integral.rs`), so a
  wrong proof panics there under `unsafe_code = deny`. Under
  `unsafe_code = allow`, the default since 2026-11-29 (ADR 0039), a wrong proof
  can become UB in release through U3 (`unchecked_*`) and U4 (`assert_unchecked`
  before `/`, `%`); debug builds still panic first at the `debug_assert!` each
  form carries. `Within` chose a safe storage path too
  (`arena/fin/PLAN_WITHIN.md` DW3).
- **One proof per operator / per single width.** Per RHS because
  "`Percent / Percent` may be proven while `Percent / u8` is not" (DB4); every
  width as the "same rule as domain folding and zero probes" (DB3).
- **Proofs on by default for every integer** (DB1: "Proofs apply automatically;
  `prove` only adds the requirement", reason "unobservable except removed
  impossible panics"). Reversed by `5d14cb7`; reason not recorded.
- **Float proofs.** "Rounding, NaN, and signed zeros need directed-rounding
  interval arithmetic; separate design"; `prove`/`proven` on floats is an error.
- **Cross-type proofs in the macro** ("the macro sees one type"). Done later by
  `Within` with rustc-evaluated const proofs (ADR 0024).

## Consequences

- Superseded by the budget (amendment below): every width is proven by default
  within 8 intervals.
- `Shl` never gets a proof or proof doc; only `Shr`/`ShrAssign` do.
- Xor's friend `BitXorAssign` now uses `binary_op`'s proof doc
  (`master@00b5970:PLAN.md` P6.4), but no accepted domain proves xor for a raw
  right-hand side, so that doc is unreachable and untested.
- Three fast proof tests (proven division, proven core-int method, unproven add
  keeps validation) were deleted as covered by asm tests that only run in the
  slow set (default features); not restored.

## Amendment 2026-11-28: `master@23254e2:PLAN_1.md` (Phases 5, 6, 9)

- **Wording**: `prove` is "a checked requirement", here, in
  `examples/my_proven.rs` and in README; the stale `new_unchecked` claim is
  corrected (above).
- **Policy per `enforcement`**, at `panic_at = anything`: `sequential` and
  `counter` → `Checked`; `int` at `strict` → `Checked`; `int` at
  `lax`/`invariant` → `Wrapping`; wrapping profiles → `Wrapping`
  (`closure_policy`, ADR 0036).
- **New obligations** (`master@23254e2:PLAN_1.md` §4.1), all at every pointer
  width, for valid operands: overflow precheck (the hull of exact results fits;
  emits `wrapping_*`); `/ 0` and `% 0` (the divisor's domain excludes 0,
  same-type right-hand side only); `MIN / -1` (lhs excludes `MIN` or rhs
  excludes -1); `-x`, `abs(x)` (the domain excludes `MIN`); `ilog*`, `isqrt`
  arguments; `next_power_of_two` (maximum ≤ 2^(BITS-1)). At `strict` they also
  remove the prechecks typekin adds in place of rustc's. A proof never changes a
  signature (L29 superseded, ADR 0028): it changes how a form is computed and
  adds the doc line.
- **Formal evidence (D9).** Proofs need formal evidence; tests serve only as
  regression checks. Only `ClosureOp` × `Policy` × `Rhs` combinations listed in
  an evidence table may return `Closure::Proven`.
  - **Q10 (answered 2026-11-28): written proofs only.** Each rule gets a written
    lemma over the exact integers, with the per-width bounds as parameters; no
    solver or model checker is involved.
- **Budget** (`master@23254e2:PLAN_1.md` §4.3): proofs on by default at every
  width when each operand's domain has at most 8 intervals at every width;
  `with = proven` up to `MAX_INTERVALS = 16`; `without = proven` off; `prove`
  implies them. This replaces the `u8`/`i8`-only default above. Cost grows with
  interval count, not value count (`master@23254e2:PLAN_1.md` §8).
  - **Q11 (answered 2026-11-28):** default ≤ 8 intervals, `with = proven` up to
    the hard cap of 16.
- **`unsafe`.** The "Rejected alternatives" entry on `assert_unchecked` holds
  only under `unsafe_code = deny`. ADR 0039 adds it (U1, U4) and answers its
  objections; since 2026-11-29 `unsafe_code = allow` is the default, so a wrong
  proof can become UB in release (U3, U4), with a `debug_assert!` of each
  assumed fact in debug builds.

## Amendment 2026-11-29: written evidence (`master@23254e2:PLAN_1.md` Phase 5)

Q10 chose written proofs. Each lemma below states what one rule of
`src/zz_domain_closure.rs`, `src/zz_domain_within.rs` or
`src/zz_domain_within_const.rs` computes and why it is sound. Integers are
mathematical integers (`Int` is a sign and a `u128` magnitude, so every value of
every type up to `i128`/`u128`, and every sum, difference and quotient of two
such values, is representable or reported as `Ext::Below`/`Above`). One pointer
width at a time: the type is `T = [m, M]` with `m = ty.min`, `M = ty.max`,
`n = ty.bits`; a proof holds at a width when it holds for that width's `T` and
domain `D ⊆ T`, and `closure` requires every width. Values of `T` are read as
two's complement bit patterns where bit operations apply.

The obligation of a closure proof of `op` under `policy` with right-hand side
`R` (`D` for `SameDomain`, `T` for `Full`, every non-negative integer for
`Shift`, nothing for `Unary`) is: for every `a ∈ D` and `b ∈ R`, if `policy`'s
semantics of `op` yields a value `v` (`eval`), then `v ∈ D`. Operands that yield
no value (zero divisor, `isqrt` of a negative, overflow under `Checked`, a shift
amount `≥ n` under `Checked`) never produce a value anyone stores, so they are
vacuous.

### Interval analysis

- **E1 (split).** `split` replaces each interval `[l, h]` with `l < 0 ≤ h` by
  `[l, -1]` and `[0, h]` and keeps the others. The parts cover exactly the same
  values and each part is sign-homogeneous: all its values are `< 0`, or all
  `≥ 0`.
- **E2 (enclosure).** `prove` returns `Ok` when the domain is empty or all of
  `T` (every value is valid or none exists), or when every hull lies inside one
  interval of `D` (`encloses`). If each hull contains every value the operation
  yields on its part pair (E3-E8), every yielded value lies in `D`. Above
  `MAX_INTERVALS` intervals per operand nothing is proven.
- **E3 (corners).** For sign-homogeneous `A = [al, ah]` and `B = [bl, bh]` with
  `0 ∉ B` where `op` divides, the exact `+`, `-`, `*`, truncating `/`,
  `div_euclid` and `midpoint` attain their least and greatest values over
  `A × B` at corners. Each is monotone in `a` for fixed `b` and monotone in `b`
  for fixed `a` over the box: `+`, `-` and `midpoint` (`(a + b) / 2` rounded
  toward zero for signed, down for unsigned, never overflowing) trivially; `*`
  is linear in each argument; `a / b` and `a / |b|` are monotone in `b` on an
  interval excluding 0 and linear in `a`, and truncation, `floor` (`div_euclid`
  by `b > 0`) and `ceil` (`div_euclid` by `b < 0`, which is `-floor(a / |b|)`)
  are monotone. A function monotone in each argument separately reaches its
  extremes over a box at corners: for each `a` the extreme over `b` is at `bl`
  or `bh`, and `a ↦ f(a, bl)`, `a ↦ f(a, bh)` are monotone. `hulls` removes 0
  from divisor parts (`[0, h]` becomes `[1, h]`, `[0, 0]` yields nothing), as E1
  leaves 0 only at the start of a non-negative part. A corner that leaves `Int`
  is `Below`/`Above`, which E8 treats as out of `T`.
- **E4 (remainder).** For sign-homogeneous `A`, `B` with `0 ∉ B`, let
  `bmin = min |b|`, `bmax = max |b|`. `rem` (sign of the dividend, `|r| < |b|`,
  `r = a` when `|a| < |b|`) and `rem_euclid` (`0 ≤ r < |b|`) satisfy: for
  `a ≥ 0` both equal `a mod |b|`, which is `a` itself when `ah < bmin` and
  otherwise lies in `[0, min(ah, bmax - 1)]` (`r ≤ a`, `r < |b|`); for `a < 0`,
  `rem` is `a` when `|al| < bmin` (`|al|` is the largest magnitude) and
  otherwise lies in `[-min(|al|, bmax - 1), 0]`; `rem_euclid` is `a + |b|` when
  `|al| ≤ bmin` (then `-|b| ≤ a < 0`, and `a = -|b|` gives 0 = `a + |b|`), whose
  range is `[al + bmin, ah + bmax]`, and otherwise lies in `[0, bmax - 1]`.
  `rem_hull` returns exactly these hulls. They also hold `MIN % -1` and
  `MIN.rem_euclid(-1)`, which wrap to 0 (`[0, 0]` here) and yield nothing under
  `Checked`.
- **E5 (bit operations).** Two's complement, `n` bits; clearing a bit other than
  the sign bit lowers a value, setting one raises it, and `a & b`, `a | b`,
  `a ^ b` are negative exactly when both, either, exactly one sign bit is set.
  With `mask(x) = 2^bitlen(x) - 1` and `!x = -x - 1`:
  - `&`: both `≥ 0`: `0 ≤ a & b ≤ min(a, b) ≤ min(ah, bh)`. One `≥ 0`: the
    result is `≥ 0` and at most that operand's maximum. Both `< 0`: the result
    is `≤ min(a, b) ≤ min(ah, bh)`, and with `k = max(bitlen(!al), bitlen(!bl))`
    every `a ≥ al` has `!a < 2^k`, so `a` (and `b`) has every bit from `k` up
    set, so does `a & b`, and `a & b ≥ -2^k`.
  - `|`: both `≥ 0`: `max(al, bl) ≤ max(a, b) ≤ a | b ≤ mask(max(ah, bh))`.
    Otherwise the result is negative, so `≤ -1`, and `≥` the negative operand's
    minimum (setting bits raises it), or `≥ max(al, bl)` when both are negative.
  - `^`: both `≥ 0`: `[0, mask(max(ah, bh))]`; both `< 0`: `a ^ b = !a ^ !b`
    with `0 ≤ !a ≤ !al`, so `[0, mask(max(!al, !bl))]`; mixed:
    `a ^ b = !(a ^ !b)` with `0 ≤ a ^ !b ≤ mask(max(ah, !bl))` (and
    symmetrically), so `[!mask(…), -1]`. Bit operations on values of `T` stay in
    `T`.
- **E6 (shifts).** `a >> s` is `floor(a / 2^s)`: for `a ≥ 0` non-decreasing in
  `a` and non-increasing in `s`, for `a < 0` non-decreasing in both, so over
  `[lo, hi] × [smin, smax]` it lies in `[lo >> smax, hi >> smin]` (`a ≥ 0`) or
  `[lo >> smin, hi >> smax]` (`a < 0`). `amounts` gives the effective amounts of
  any amount set (a `Shift` right-hand side, or a same-type or full one,
  negatives included): under `Wrapping` the amount is taken modulo `n`
  (Euclidean), so all of `[0, n - 1]` unless every amount is already in it;
  under `Checked` (and `Saturating`) amounts outside `[0, n - 1]` yield nothing,
  so `[max(lo, 0), min(hi, n - 1)]`; `UnboundedShr` treats amounts `≥ n` (and
  negative ones, as a `u32` conversion would) as `n`, where `a >> n` is 0 or -1.
  No effective amount means nothing is yielded.
- **E7 (unary).** On a sign-homogeneous `[lo, hi]`: `-a` lies in `[-hi, -lo]`;
  `!a = -a - 1` (`M - a` unsigned) in `[!hi, !lo]`; `|a|` in `[lo, hi]` for
  `a ≥ 0` and `[-hi, -lo]` for `a < 0`; `isqrt` is non-decreasing, so
  `[isqrt(lo), isqrt(hi)]`, and a negative part yields nothing.
- **E8 (settle).** Given a hull `[lo, hi]` of exact results:
  - Operations that never leave `T` (`%`, `rem_euclid`, bit operations, shifts,
    `!`, `midpoint`, `isqrt`), and every operation under `Checked`, yield only
    exact results inside `T`: `[max(lo, m), min(hi, M)]`, nothing when empty.
  - Under `Saturating`, an exact result outside `T` becomes `m` or `M`, so the
    clamped hull holds every result; a hull inside `T` is unchanged under every
    policy.
  - Under `Wrapping`, `/`, `div_euclid`, `-` and `abs` on a signed type leave
    `T` only at `M + 1` (`|a / b| ≤ |a| ≤ 2^(n-1)`, `div_euclid(a, b) ≥ a` for
    `a < 0`, `b ≥ 1`, and `≤ |a|` for `b ≤ -1`; `-a`, `|a| ≤ 2^(n-1)`), which
    wraps to `m`: a hull `[lo, M + 1]` with `lo ≥ m` becomes `[lo, M]` and
    `[m, m]`. Any other hull outside `T` under `Wrapping` is unbounded: not
    proven.

### Forms and the subset check

- **E9 (breakpoints and periods).** `Shape` collects, per leaf, the values where
  the leaf's truth may change and a period it repeats with in between: an
  interval `[l, h]` on the value changes at `l` and `h + 1`; `!{c}` at `c` and
  `c + 1`; `mul(d)` repeats with `d` (`x ≡ 0 mod d` depends on `x mod d`, also
  for negatives); `is_positive`/`is_negative`/`signum` change at 0 and 1;
  `is_power_of_two` at every `2^k` and `2^k + 1`; `rem_euclid(k) in …` repeats
  with `k`; `leading_zeros`/`leading_ones` are constant between the patterns
  `0`, `2^j` and `2^n - 2^j` (wrapped into `T`); away from its special value (0,
  or all ones), `trailing_zeros(x) = k` iff `x ≡ 2^k mod 2^(k+1)`, so when the
  test agrees on every result from `K + 1` up the truth depends on
  `x mod 2^(K+1)`; the monotone lenses map a lens boundary `c` back to values:
  `|x - a| ≥ c` iff `x ≥ a + c` or `x ≤ a - c` (and `unsigned_abs` with
  `a = 0`), `x.div_euclid(k) ≥ c` iff `x ≥ c·k` for the only divisors the parser
  accepts, `k ≥ 2`, and `isqrt(x) ≥ c` iff `x ≥ c²` for `c ≥ 0` (always true for
  `c < 0`, where the extra breakpoint is harmless); `d | |x - a|` iff
  `x ≡ a mod d`, `d | floor(x / k)` depends on `x mod k·d`;
  `count_ones`/`count_zeros` and `isqrt` with `mul` have no shape (`Opaque`).
  Breakpoints outside `T` change nothing inside it. Since `And`, `Or` and `Not`
  of leaves are constant wherever all leaves are, between consecutive
  breakpoints the whole domain is constant on each residue class of the lcm `P`
  of the periods.
- **E10 (sampling).** For each segment `[s, e]` and residue `r mod P`, `sample`
  evaluates the domain at the first member of the class in the segment
  (`first_member`), exactly (`eval`), and by E9 that decides every member up to
  `last_member`; runs of the same class in adjacent segments merge. The pieces
  hold exactly the domain's values: a form is exact. A visible value field
  publishes `Form::full`, which holds every value of `T`. Under
  `enforcement = lax` no form is published (ADR 0036).
- **E11 (subset check).** Forms keep piece ends as members and sort pieces by
  `(residue, lo)`. `__typekin_within_outside` finds a source member outside
  `[min, max]` when one exists: a piece starting below `min` starts with one,
  and a piece ending above `max` holds a first member past it (`after`, else
  `hi`). With `L = lcm(source modulus, target modulus)`, each source piece
  splits into `L / source modulus` progressions of stride `L`; all points of one
  progression are congruent modulo `L`, so modulo the target modulus: one
  residue `r`. `__typekin_within_walk` keeps the invariant that every point
  before `point` is covered: it skips target pieces of residue `r` that end
  before `point` (they cover no later point either), stops when the next one
  starts after `point` (pieces sorted by `lo` cannot cover it, so `point` is a
  counterexample), and otherwise the piece covers every point of the progression
  up to its end (same residue, between its ends), so it jumps to the first point
  past that end. A gap too large to measure is reported as uncovered; a jump
  beyond `u128::MAX` is beyond every value, so beyond the piece's end. `Proven`
  therefore means every source member lies in `[min, max]` and in a target
  piece. The step budget bounds the work and reports `Budget`, never `Proven`.
  With E10, a source's exact form and a target's exact form make `Proven` mean
  "every value the source holds is valid for the target".
- **E12 (successor).** `successor_closed`: when the domain is one interval
  `[l, M]` at every width, `v + 1` for `v` in it is either in it or past `M`,
  where `next` has no result.

### Obligations (`master@23254e2:PLAN_1.md` Phase 6)

- **E13 (no overflow).** `ResolvedDomain::fits`: E2 and E3 (E7 for unary
  operators) give, per sign-split part, a hull of every exact result on valid
  operands, zero divisors left out. When every hull lies in `[m, M]` at every
  width, no exact result overflows, so for every valid pair with a nonzero
  divisor `wrapping_op(a, b) = a op b = checked_op(a, b).unwrap()`. Replacing a
  check-then-panic with the wrapping operation changes no result, and removes a
  panic that could not happen.
- **E14 (exclusion and bounds).** `excludes_in(v)` evaluates exact membership
  (`ResolvedDomain::contains`) of `v(T)` at every width, so no valid operand
  equals `v`: no zero divisor, no `MIN` for `-a`, `abs`, `MIN / -1`, `MIN % -1`
  (a same-type divisor may instead exclude -1). `within(lo, hi)` (E1) bounds
  every valid value, so `ilog2`/`ilog10` (`≥ 1`), `ilog` (`≥ 2`, its base from
  the same domain), `isqrt` (`≥ 0`) and `next_power_of_two` (`≤ 2^(BITS - 1)`)
  never reach their panics. The primitive function then computes the same value
  its checked twin would have returned in `Some`.

These apply where typekin itself checks first (`strict`, `sequential`), at
`panic_at = anything`, outside `lax`, with `proven` on (`Maker::obligation`).
`valid` callbacks only reject more values, so the domain alone decides. Shift
amounts and `pow` exponents are raw and never proven.

### Budget

Proofs are on by default for every integer width. A proof runs only when the
domain has at most 8 intervals at every width; `with = proven` (or
`prove = [...]`) raises that to 16, beyond which the analysis attempts nothing
(`MAX_INTERVALS`). Cost grows with the interval count, not the value count.

### Evidence table

`src/zz_domain_closure.rs` `EVIDENCE` lists the combinations this evidence
covers; `ResolvedDomain::closure` answers `Closure::Unevidenced` for any other,
and `prove` reports it. E8 maps a hull through each policy, so every row holds
under `Checked`, `Wrapping` and `Saturating`:

| `ClosureOp`                                        | Right-hand sides              | Lemmas         |
|----------------------------------------------------|-------------------------------|----------------|
| `Add`, `Sub`, `Mul`, `Div`, `DivEuclid`, `Midpoint` | `SameDomain`, `Full`          | E1-E3, E8      |
| `Rem`, `RemEuclid`                                 | `SameDomain`, `Full`          | E1, E2, E4, E8 |
| `BitAnd`, `BitOr`, `BitXor`                        | `SameDomain`, `Full`          | E1, E2, E5, E8 |
| `Shr`, `UnboundedShr`                              | `Shift`, `SameDomain`, `Full` | E1, E2, E6, E8 |
| `Neg`, `Not`, `Abs`, `Isqrt`                       | `Unary`                       | E1, E2, E7, E8 |

`Within` proofs (ADR 0024) and packed window proofs (ADR 0023) rest on E9-E11;
`next`'s skipped validation on E12. The exhaustive 8-bit soundness sweeps in
`src/unit/t_domain_closure.rs` and the form differential tests stay as
regression checks; they are not the evidence.

## Amendment 2026-11-29: wider eligibility (ADR 0033 D0.7)

Where the domain is not a union of plain intervals on the value at some width,
`ResolvedDomain::intervals` (`src/zz_domain_closure.rs`) now reads its exact
value set from `ResolvedDomain::values(width)` when that form has modulus 1.
Holes (`!{c}`, `!(a..b)`, the `!= 0` of `with = non_zero`) and lenses with
breakpoints only (`abs`, `abs_diff`, `div_euclid`, `isqrt`, `leading_zeros`,
`is_power_of_two`, …) become eligible; periodic atoms (`mul`, `rem_euclid`,
`trailing_zeros`), lenses without a shape (`count_ones`) and forms over the caps
(`MAX_EVALUATIONS`, `MAX_PIECES`) stay ineligible, reported with their atom as
before.

- **E15 (forms of modulus 1).** A form of modulus 1 has the single residue 0,
  which every integer has, so `x` is a member iff `lo ≤ x ≤ hi` for some piece:
  the members are exactly the union of the pieces' intervals `[lo, hi]`. By E10
  the form holds exactly the domain's values at that width, so this
  `IntervalSet` is the domain at that width, as a domain written as plain
  intervals is. E1-E8, E12, E13 and E14 take the domain only as that set, so
  they hold for it unchanged.
- **One owner.** Every reader of the domain's intervals takes them from the same
  query: closure proofs, the obligations (`fits`, `within`), `next`'s
  `successor_closed` and the budget (`interval_count`). A hole counts the
  intervals it leaves against the budget: `..=100 & !{10} & !{20}` has 3.
- **Generated code.** More operations construct through `_proven` and carry the
  "Cannot fail validation" doc line, and more of the checks typekin adds are
  removed; values, layout and signatures do not change (no signature depends on
  a proof).
- **`prove`.** Lists that failed with "`…` is opaque to closure proofs" for
  these atoms now expand, or fail with a counterexample or the reachable
  results: `domain = ..=100 & !{50}, prove = math_div` reports that
  `100 / 2 = 50` lies outside the domain.
- **Cost.** Only a modulus of 1 is sampled, one evaluation per segment between
  breakpoints, under `MAX_EVALUATIONS`.
- **Tests.** The exhaustive 8-bit soundness sweeps (and the 128-bit samples) in
  `src/unit/t_domain_closure.rs` include domains with holes and lenses
  (`SHAPED`); `src/unit/t_proof.rs` checks a wide lens domain's proven expansion
  and a hole's counterexample; `src/e2e/test_domain.rs` uses `prove` lists over
  a lens domain and a domain with a hole.

## Sources

- `556c009:PLAN_COMPILE_TIME.md` §1.4, §2, §B.2, §B.3, DB1–DB7, §5
- commit `5d14cb7` ("proven: closure proofs default on for u8/i8, opt-in for
  wider integers")
- `arena/fin/PLAN_WITHIN.md` §1.2, §10, DW3; `master@00b5970:PLAN.md` P6.4
- `a03de93:PLAN_TODO.md`; omp sessions 01a1a37f (2026-11-03), 01a1a64e
  (2026-11-04); `66ecab3:float-plan.md`, `master@a2c7f6c:PLAN.md`,
  `master@8d41b61:PLAN.md`, `ceaa744:PLAN_REFACTOR.md`
