# ADR 0005: Closure proofs

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12)
- Related: `typekin-macros/src/domain/closure.rs` (`ResolvedDomain::closure`, `analyze`, `intervals`, `interval_count`,
  `fits`, `fits_in`, `excludes_in`, `successor_closed`, `EVIDENCE`, `MAX_INTERVALS`),
  `typekin-macros/src/domain/within.rs` (`Shape`, `sample`, `ResolvedDomain::values`, `MAX_EVALUATIONS`, `MAX_PIECES`),
  `typekin-macros/src/domain/within_const.rs`, `typekin-macros/src/integral/proof.rs` (`closure_policy`,
  `proofs_available`, `proven`, `within_budget`, `obligation`, `slot_proven`, `proof_doc`, `check_prove`,
  `prove_target`, `op_closure`, `DEFAULT_BUDGET`, `MAX_BUDGET`), `typekin-macros/src/integral/compute.rs` (`panicking`,
  `check_free`, `unproven`), `typekin-macros/src/integral/cfg.rs` (`settle_proven`),
  `typekin-macros/src/integral/items.rs` (`make_proven`), `typekin-macros/src/zmachinery/zz_forward.rs` (`Structural`,
  the `proof` column of the integer group tables), `typekin-macros/src/zmachinery/zz_lib.rs`
  (`ValidationCfg::neg_closed`, `abs_closed`), `typekin-macros/src/domain/int.rs` and
  `typekin-macros/src/domain/float.rs` (`symmetric`, `abs_closed`),
  `typekin-macros/src/ztests/unit/t_domain_closure.rs`, `typekin-macros/src/ztests/unit/t_domain_prover.rs`,
  `typekin-macros/src/ztests/unit/t_proof.rs`, `typekin-macros/src/ztests/e2e/test_domain.rs`,
  `typekin-macros/examples/my_proven.rs`, `xscript/select_asm/count.py`, README "The Catch"; ADR 0002 (domain), ADR 0003
  (pointer widths), ADR 0006 (`refine`), ADR 0008 (`checked`), ADR 0009 (rustc's checks), ADR 0011 (`unsafe_code`), ADR
  0014 (profiles, `next`), ADR 0016 (`saturating`), ADR 0020 (slots), ADR 0021 (checked forms), ADR 0026 (`Within`), ADR
  0029 (packed)

## Context

`Percent(u8)` with `domain = ..=100`: `Percent / Percent`, `%` and `midpoint` can never leave the domain, yet the
assembly still had a redundant `cmpb $101 … panic_fmt`. LLVM folds simple ranges but cannot see a general `domain`.
Something has to know that the result is in range.

## Decision

### What a proof decides

- typekin proves closure itself at expansion time: interval arithmetic over the resolved domain. For an operation, a
  right-hand side and an overflow policy, `ResolvedDomain::closure` answers `Proven` (every result of valid operands is
  valid at every pointer width), `Refuted` (a counterexample), `Unknown` (the hull of reachable results), or
  `Ineligible` (the first atom it cannot read).

- A proven result constructs through `_proven`, which skips validation, keeps
  `::core::debug_assert!(validation, "typekin closure proof violated")`, and builds through the normal storage path. It
  is free in release.

- A proof must hold at **every pointer width** (ADR 0003), the same rule as domain folding and the zero probe.

- A proof is made **per right-hand side**: `SameDomain` (another value of the wrapper), `Full` (a raw primitive or a
  friend: every value of the subject type), `Shift` (any amount), `Unary`. A `Full` proof implies the same-type one; a
  same-type proof applies only to the same-type impls (ADR 0020). `Port | Port` is proven, `Port | u16` is not:

  ``` rust
  #[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
  pub struct Port(u16);
  ```

- The policy says what overflow does, and the proof covers exactly the results that policy yields:

  +------------------------------------------------------------------------------------+--------------+
  | Where                                                                              | Policy       |
  +====================================================================================+==============+
  | operators with checked arithmetic (`sequential`, `counter`)                        | `Checked`    |
  +------------------------------------------------------------------------------------+--------------+
  | `int`, the wrapping profiles; bit operators and `!` always                         | `Wrapping`   |
  +------------------------------------------------------------------------------------+--------------+
  | checked forms (ADR 0021) of checked, primitive, or saturating operators            | `Checked`    |
  +------------------------------------------------------------------------------------+--------------+
  | checked forms of operators with wrapping arithmetic                                | `Wrapping`   |
  +------------------------------------------------------------------------------------+--------------+
  | integer forwards `checked_*`, `strict_*`, `midpoint`, `isqrt`, `unbounded_shr`     | `Checked`    |
  +------------------------------------------------------------------------------------+--------------+
  | integer forwards `saturating_*`                                                    | `Saturating` |
  +------------------------------------------------------------------------------------+--------------+
  | integer forwards `wrapping_*`, `abs`, `rem_euclid`, `div_euclid`                   | `Wrapping`   |
  +------------------------------------------------------------------------------------+--------------+

  A plain operator panics with overflow checks and wraps without them (Cargo's `overflow-checks`, ADR 0009); the wrapped
  results cover both. The `saturating` profile's operators clamp into the domain and build through `_proven` by
  construction (ADR 0016).

- Not proven: `<<` (`Shl` has no `ClosureOp`; `Shr` and `UnboundedShr` do), `pow`, and the `ilog*` results. Shift
  amounts and `pow` exponents are raw: no obligation is ever proven about them.

- Proofs that choose `_proven` or remove checks read the accepted domain; the doc lines and `prove` read the API domain
  (ADR 0006).

### Eligibility

- Integer wrappers only, validated by their domain alone: no `valid` callbacks (opaque to proofs; any callback blocks
  them), and not under the `checked` profile. There every result is validated (ADR 0008), and `proven`,
  `max_proof_budget` and `prove` are errors
  (`` the `checked` profile validates every result and takes no closure proofs ``, and for `prove`
  `` … takes no `prove` ``).
- The domain's values must be a union of intervals at every width. `ResolvedDomain::intervals` reads its plain intervals
  on the value, else the exact form `ResolvedDomain::values(width)` where that form has modulus 1 (E15). Holes (`!{c}`,
  `!(a..b)`, the `!= 0` of packed's `with = non_zero`) and lenses with breakpoints only (`abs`, `abs_diff`,
  `div_euclid`, `isqrt`, `leading_zeros`, `is_power_of_two`, …) are eligible, and so is `ilog2`, which typing has
  already turned into intervals (ADR 0002). Periodic atoms (`mul`, `rem_euclid`, `trailing_zeros`), lenses without a
  shape (`count_ones`), and forms over the caps (`MAX_EVALUATIONS`, `MAX_PIECES`) are ineligible, reported with their
  atom.
- **One owner.** Every reader of the domain's intervals takes them from `intervals`: closure proofs, the obligations
  (`fits`, `excludes_in`), `next`'s `successor_closed` (ADR 0014), and the budget (`interval_count`). A hole counts the
  intervals it leaves against the budget: `..=100 & !{10} & !{20}` has 3.

### Evidence requirement

- Proofs need formal evidence; tests serve only as regression checks. Each rule has a written lemma over the exact
  integers, with the per-width bounds as parameters (E1-E15 below); no solver or model checker is involved.
- Only the `ClosureOp` × `Policy` × `Rhs` combinations listed in `EVIDENCE` may return `Closure::Proven`. Every
  combination the prover asks is listed: a unit test (`t_domain_closure.rs`) enumerates them from the operators' closure
  questions (`op_closure`) and the `core_int` rows' proofs, and `closure` asserts it (decided 2026-12-12; the
  `Closure::Unevidenced` answer it replaced was unreachable).

### Budget and the `proven` flag

- `proven` is on by default for every integer width. A proof runs only when the domain has at most 8 intervals at every
  width (`DEFAULT_BUDGET`); `with = max_proof_budget` or `prove = [...]` raises that to 16 (`MAX_BUDGET`, the analysis's
  own cap `MAX_INTERVALS`), beyond which nothing is attempted. Cost grows with the interval count, not the value count.
- `without = proven` turns proofs off. `prove` beside it is an error
  (`` `prove` needs closure proofs; remove `without = proven` ``), and so is `with = max_proof_budget`.

### Obligations: checks a proof removes

Where typekin itself checks first (the checked arithmetic of `sequential` and `counter`), outside the `checked` profile,
with `proven` on and the domain within budget (`Maker::obligation`), a proof also removes the checks the domain makes
impossible (`check_free`). rustc's own checks (overflow under `overflow-checks`, `/ 0`, `MIN / -1`, the panics of the
forwards) stay rustc's (ADR 0009): typekin adds no check of its own there for a proof to remove. Each obligation holds
at every pointer width for valid operands:

- **Overflow** (`+`, `-`, `*`): the hull of exact results fits the type (E13); the operation is emitted as `wrapping_*`.
- **`-x`**: a signed domain excludes `MIN` (E14); the wrapping form computes the same.

`valid` callbacks only reject more values, so the domain alone decides an obligation. Under `unsafe_code = allow` a
proven `+`, `-`, `*` is written `unchecked_*` (U3), with a `debug_assert!` of the fact (ADR 0011); `int`'s raw operator
becomes the same `unchecked_*` under the same overflow obligation, though it has no check for the proof to remove. A
proof never changes a signature: it changes how a form is computed and adds the doc line.

### Structural `Neg` and `abs`

- `Neg` and `abs` also skip validation where the domain's shape proves the result valid, per atom and conservatively:
  `Neg` for symmetric atoms (`-a..=a`, `!{0}`, `mul(c)`, images of `unsigned_abs`/`abs`), and `abs` additionally for
  intervals with a non-negative lower bound and the positive predicates (`is_positive`, `is_power_of_two`; floats
  `is_sign_positive`); `&` and `|` keep the property. No callbacks.
- `signum` skips validation the same way where every result it can give is valid at every width: an integer domain holds
  `-1` where it has a negative value and `1` where it has a positive one (read from its intervals); a float domain holds
  `-1.0` where it may admit a sign-negative number, `1.0` where it may admit a sign-positive one, and NaN of both signs
  where it admits NaN (`core` leaves the sign of `signum(NaN)` open). No callbacks.
- These proofs do not depend on `proven` or the budget, and they cover floats, which have no closure proofs (ADR 0004).
  `prove = [neg]` and `prove = [abs]` accept them.

### `prove`

- `prove = [...]` is a checked requirement: each listed operation must be proven over the API domain, or expansion fails
  with a counterexample, the reachable results, the blocking atom, or the missing evidence. It **only checks**: emission
  never consults it, so `prove` cannot change which `_proven` paths exist. It raises the budget like `max_proof_budget`.
- An entry names an operator by its `core::ops` method (`add`, `sub`, `mul`, `div`, `rem`, `bitand`, `bitor`, `bitxor`,
  `shl`, `shr`, `not`, `neg`; a same-type right-hand side), the same with a primitive integer or friend right-hand side
  (`div(u8)`), or an integer `core_*` method that has a proof (`midpoint`, `isqrt`, `wrapping_add`, …). An operator's
  checked forms are the operator's (ADR 0021) and are not listed separately.

``` rust
#[typekin::integral(domain = ..=100, prove = [div, rem, midpoint])]
pub struct Percent(u8);
```

The README example's failure when `add` is added to the list:

``` text
error: `Percent + Percent` is not closed: 1 + 100 = 101 is outside `..=100`
```

Likewise `domain = ..=100 & !{50}` with `prove = [div]` reports that `100 / 2 = 50` lies outside the domain. A
counterexample that holds only at some widths ends in `at {width}-bit pointer width`. Without a counterexample the error
names the reachable results (`` cannot prove `{expression}`: results may reach {lo}..={hi}, outside `{domain}` ``); an
ineligible domain names its atom (`` `prove` needs an interval domain; `{atom}` is opaque to closure proofs ``). Other
errors: an unknown or ungenerated operation, a right-hand side type on a method or one that is neither a primitive
integer nor a friend, no domain, `valid` callbacks, the `checked` profile, a float type
(`closure proofs support integer wrappers only`).

### Documentation

- Proven items carry the doc line "Cannot fail validation: every result lies in the domain `…` at every pointer width
  (proven by typekin at expansion)", with the API domain as written, and only where the proof also holds over it (ADR
  0006). Infallibility is caller-visible API. `Shl` never gets the line; `Shr` and `ShrAssign` do.

## Evidence

### Written lemmas

Each lemma states what one rule of `domain/closure.rs`, `domain/within.rs` or `domain/within_const.rs` computes and why
it is sound; the code cites them by number. Integers are mathematical integers (`Int` is a sign and a `u128` magnitude,
so every value of every type up to `i128`/`u128`, and every sum, difference and quotient of two such values, is
representable or reported as `Ext::Below`/`Above`). One pointer width at a time: the type is `T = [m, M]` with
`m = ty.min`, `M = ty.max`, `n = ty.bits`; a proof holds at a width when it holds for that width's `T` and domain
`D ⊆ T`, and `closure` requires every width. Values of `T` are read as two's complement bit patterns where bit
operations apply.

The obligation of a closure proof of `op` under `policy` with right-hand side `R` (`D` for `SameDomain`, `T` for `Full`,
every non-negative integer for `Shift`, nothing for `Unary`) is: for every `a ∈ D` and `b ∈ R`, if `policy`'s semantics
of `op` yields a value `v` (`eval`), then `v ∈ D`. Operands that yield no value (zero divisor, `isqrt` of a negative,
overflow under `Checked`, a shift amount `≥ n` under `Checked`) never produce a value anyone stores, so they are
vacuous.

#### Interval analysis

- **E1 (split).** `split` replaces each interval `[l, h]` with `l < 0 ≤ h` by `[l, -1]` and `[0, h]` and keeps the
  others. The parts cover exactly the same values and each part is sign-homogeneous: all its values are `< 0`, or all
  `≥ 0`.
- **E2 (enclosure).** `prove` returns `Ok` when the domain is empty or all of `T` (every value is valid or none exists),
  or when every hull lies inside one interval of `D` (`encloses`). If each hull contains every value the operation
  yields on its part pair (E3-E8), every yielded value lies in `D`. Above `MAX_INTERVALS` intervals per operand nothing
  is proven.
- **E3 (corners).** For sign-homogeneous `A = [al, ah]` and `B = [bl, bh]` with `0 ∉ B` where `op` divides, the exact
  `+`, `-`, `*`, truncating `/`, `div_euclid` and `midpoint` attain their least and greatest values over `A × B` at
  corners. Each is monotone in `a` for fixed `b` and monotone in `b` for fixed `a` over the box: `+`, `-` and `midpoint`
  (`(a + b) / 2` rounded toward zero for signed, down for unsigned, never overflowing) trivially; `*` is linear in each
  argument; `a / b` and `a / |b|` are monotone in `b` on an interval excluding 0 and linear in `a`, and truncation,
  `floor` (`div_euclid` by `b > 0`) and `ceil` (`div_euclid` by `b < 0`, which is `-floor(a / |b|)`) are monotone. A
  function monotone in each argument separately reaches its extremes over a box at corners: for each `a` the extreme
  over `b` is at `bl` or `bh`, and `a ↦ f(a, bl)`, `a ↦ f(a, bh)` are monotone. `hulls` removes 0 from divisor parts
  (`[0, h]` becomes `[1, h]`, `[0, 0]` yields nothing), as E1 leaves 0 only at the start of a non-negative part. A
  corner that leaves `Int` is `Below`/`Above`, which E8 treats as out of `T`.
- **E4 (remainder).** For sign-homogeneous `A`, `B` with `0 ∉ B`, let `bmin = min |b|`, `bmax = max |b|`. `rem` (sign of
  the dividend, `|r| < |b|`, `r = a` when `|a| < |b|`) and `rem_euclid` (`0 ≤ r < |b|`) satisfy: for `a ≥ 0` both equal
  `a mod |b|`, which is `a` itself when `ah < bmin` and otherwise lies in `[0, min(ah, bmax - 1)]` (`r ≤ a`, `r < |b|`);
  for `a < 0`, `rem` is `a` when `|al| < bmin` (`|al|` is the largest magnitude) and otherwise lies in
  `[-min(|al|, bmax - 1), 0]`; `rem_euclid` is `a + |b|` when `|al| ≤ bmin` (then `-|b| ≤ a < 0`, and `a = -|b|` gives
  0 = `a + |b|`), whose range is `[al + bmin, ah + bmax]`, and otherwise lies in `[0, bmax - 1]`. `rem_hull` returns
  exactly these hulls. They also hold `MIN % -1` and `MIN.rem_euclid(-1)`, which wrap to 0 (`[0, 0]` here) and yield
  nothing under `Checked`.
- **E5 (bit operations).** Two's complement, `n` bits; clearing a bit other than the sign bit lowers a value, setting
  one raises it, and `a & b`, `a | b`, `a ^ b` are negative exactly when both, either, exactly one sign bit is set. With
  `mask(x) = 2^bitlen(x) - 1` and `!x = -x - 1`:
  - `&`: both `≥ 0`: `0 ≤ a & b ≤ min(a, b) ≤ min(ah, bh)`. One `≥ 0`: the result is `≥ 0` and at most that operand's
    maximum. Both `< 0`: the result is `≤ min(a, b) ≤ min(ah, bh)`, and with `k = max(bitlen(!al), bitlen(!bl))` every
    `a ≥ al` has `!a < 2^k`, so `a` (and `b`) has every bit from `k` up set, so does `a & b`, and `a & b ≥ -2^k`.
  - `|`: both `≥ 0`: `max(al, bl) ≤ max(a, b) ≤ a | b ≤ mask(max(ah, bh))`. Otherwise the result is negative, so `≤ -1`,
    and `≥` the negative operand's minimum (setting bits raises it), or `≥ max(al, bl)` when both are negative.
  - `^`: both `≥ 0`: `[0, mask(max(ah, bh))]`; both `< 0`: `a ^ b = !a ^ !b` with `0 ≤ !a ≤ !al`, so
    `[0, mask(max(!al, !bl))]`; mixed: `a ^ b = !(a ^ !b)` with `0 ≤ a ^ !b ≤ mask(max(ah, !bl))` (and symmetrically),
    so `[!mask(…), -1]`. Bit operations on values of `T` stay in `T`.
- **E6 (shifts).** `a >> s` is `floor(a / 2^s)`: for `a ≥ 0` non-decreasing in `a` and non-increasing in `s`, for
  `a < 0` non-decreasing in both, so over `[lo, hi] × [smin, smax]` it lies in `[lo >> smax, hi >> smin]` (`a ≥ 0`) or
  `[lo >> smin, hi >> smax]` (`a < 0`). `amounts` gives the effective amounts of any amount set (a `Shift` right-hand
  side, or a same-type or full one, negatives included): under `Wrapping` the amount is taken modulo `n` (Euclidean), so
  all of `[0, n - 1]` unless every amount is already in it; under `Checked` (and `Saturating`) amounts outside
  `[0, n - 1]` yield nothing, so `[max(lo, 0), min(hi, n - 1)]`; `UnboundedShr` treats amounts `≥ n` (and negative ones,
  as a `u32` conversion would) as `n`, where `a >> n` is 0 or -1. No effective amount means nothing is yielded.
- **E7 (unary).** On a sign-homogeneous `[lo, hi]`: `-a` lies in `[-hi, -lo]`; `!a = -a - 1` (`M - a` unsigned) in
  `[!hi, !lo]`; `|a|` in `[lo, hi]` for `a ≥ 0` and `[-hi, -lo]` for `a < 0`; `isqrt` is non-decreasing, so
  `[isqrt(lo), isqrt(hi)]`, and a negative part yields nothing.
- **E8 (settle).** Given a hull `[lo, hi]` of exact results:
  - Operations that never leave `T` (`%`, `rem_euclid`, bit operations, shifts, `!`, `midpoint`, `isqrt`), and every
    operation under `Checked`, yield only exact results inside `T`: `[max(lo, m), min(hi, M)]`, nothing when empty.
  - Under `Saturating`, an exact result outside `T` becomes `m` or `M`, so the clamped hull holds every result; a hull
    inside `T` is unchanged under every policy.
  - Under `Wrapping`, `/`, `div_euclid`, `-` and `abs` on a signed type leave `T` only at `M + 1`
    (`|a / b| ≤ |a| ≤ 2^(n-1)`, `div_euclid(a, b) ≥ a` for `a < 0`, `b ≥ 1`, and `≤ |a|` for `b ≤ -1`; `-a`,
    `|a| ≤ 2^(n-1)`), which wraps to `m`: a hull `[lo, M + 1]` with `lo ≥ m` becomes `[lo, M]` and `[m, m]`. Any other
    hull outside `T` under `Wrapping` is unbounded: not proven.

#### Forms and the subset check

- **E9 (breakpoints and periods).** `Shape` collects, per leaf, the values where the leaf's truth may change and a
  period it repeats with in between: an interval `[l, h]` on the value changes at `l` and `h + 1`; `!{c}` at `c` and
  `c + 1`; `mul(d)` repeats with `d` (`x ≡ 0 mod d` depends on `x mod d`, also for negatives);
  `is_positive`/`is_negative`/`signum` change at 0 and 1; `is_power_of_two` at every `2^k` and `2^k + 1`;
  `rem_euclid(k) in …` repeats with `k`; `leading_zeros`/`leading_ones` are constant between the patterns `0`, `2^j` and
  `2^n - 2^j` (wrapped into `T`); away from its special value (0, or all ones), `trailing_zeros(x) = k` iff
  `x ≡ 2^k mod 2^(k+1)`, so when the test agrees on every result from `K + 1` up the truth depends on `x mod 2^(K+1)`;
  the monotone lenses map a lens boundary `c` back to values: `|x - a| ≥ c` iff `x ≥ a + c` or `x ≤ a - c` (and
  `unsigned_abs` with `a = 0`), `x.div_euclid(k) ≥ c` iff `x ≥ c·k` for the only divisors the parser accepts, `k ≥ 2`,
  and `isqrt(x) ≥ c` iff `x ≥ c²` for `c ≥ 0` (always true for `c < 0`, where the extra breakpoint is harmless);
  `d | |x - a|` iff `x ≡ a mod d`, `d | floor(x / k)` depends on `x mod k·d`; `count_ones`/`count_zeros` and `isqrt`
  with `mul` have no shape (`Opaque`). Breakpoints outside `T` change nothing inside it. Since `And`, `Or` and `Not` of
  leaves are constant wherever all leaves are, between consecutive breakpoints the whole domain is constant on each
  residue class of the lcm `P` of the periods.
- **E10 (sampling).** For each segment `[s, e]` and residue `r mod P`, `sample` evaluates the domain at the first member
  of the class in the segment (`first_member`), exactly (`eval`), and by E9 that decides every member up to
  `last_member`; runs of the same class in adjacent segments merge. The pieces hold exactly the domain's values: a form
  is exact. A visible value field publishes `Form::full`, which holds every value of `T`.
- **E11 (subset check).** Forms keep piece ends as members and sort pieces by `(residue, lo)`.
  `__typekin_within_outside` finds a source member outside `[min, max]` when one exists: a piece starting below `min`
  starts with one, and a piece ending above `max` holds a first member past it (`__typekin_within_after`, else `hi`).
  With `L = lcm(source modulus, target modulus)`, each source piece splits into `L / source modulus` progressions of
  stride `L`; all points of one progression are congruent modulo `L`, so modulo the target modulus: one residue `r`.
  `__typekin_within_walk` keeps the invariant that every point before `point` is covered: it skips target pieces of
  residue `r` that end before `point` (they cover no later point either), stops when the next one starts after `point`
  (pieces sorted by `lo` cannot cover it, so `point` is a counterexample), and otherwise the piece covers every point of
  the progression up to its end (same residue, between its ends), so it jumps to the first point past that end. A gap
  too large to measure is reported as uncovered; a jump beyond `u128::MAX` is beyond every value, so beyond the piece's
  end. `Proven` therefore means every source member lies in `[min, max]` and in a target piece. The step budget bounds
  the work and reports `Budget`, never `Proven`. With E10, a source's exact form and a target's exact form make `Proven`
  mean "every value the source holds is valid for the target".
- **E12 (successor).** `successor_closed`: when the domain is one interval `[l, M]` at every width, `v + 1` for `v` in
  it is either in it or past `M`, where `next` has no result.

#### Obligations

- **E13 (no overflow).** `ResolvedDomain::fits`: E2 and E3 (E7 for unary operators) give, per sign-split part, a hull of
  every exact result on valid operands, zero divisors left out. When every hull lies in `[m, M]` at every width, no
  exact result overflows, so for every valid pair with a nonzero divisor
  `wrapping_op(a, b) = a op b = checked_op(a, b).unwrap()`. Replacing a check-then-panic with the wrapping operation
  changes no result, and removes a panic that could not happen.
- **E14 (exclusion).** `excludes_in(v)` evaluates exact membership (`ResolvedDomain::contains`) of `v(T)` at every
  width, so no valid operand equals `v`: no `MIN` for `-a`, which then cannot overflow, so `wrapping_neg` computes the
  exact `-a`; and no 0 where `NonZero` storage is inferred (ADR 0002, ADR 0012).

#### Eligibility

- **E15 (forms of modulus 1).** A form of modulus 1 has the single residue 0, which every integer has, so `x` is a
  member iff `lo ≤ x ≤ hi` for some piece: the members are exactly the union of the pieces' intervals `[lo, hi]`. By E10
  the form holds exactly the domain's values at that width, so this `IntervalSet` is the domain at that width, as a
  domain written as plain intervals is. E1-E8, E12, E13 and E14 take the domain only as that set, so they hold for it
  unchanged. Only a modulus of 1 is sampled for this, one evaluation per segment between breakpoints, under
  `MAX_EVALUATIONS`.

### Evidence table

`EVIDENCE` lists the combinations these lemmas cover. E8 maps a hull through each policy, so every row holds under
`Checked`, `Wrapping` and `Saturating`:

+-----------------------------------------------------+-------------------------------+----------------+
| `ClosureOp`                                         | Right-hand sides              | Lemmas         |
+=====================================================+===============================+================+
| `Add`, `Sub`, `Mul`, `Div`, `DivEuclid`, `Midpoint` | `SameDomain`, `Full`          | E1-E3, E8      |
+-----------------------------------------------------+-------------------------------+----------------+
| `Rem`, `RemEuclid`                                  | `SameDomain`, `Full`          | E1, E2, E4, E8 |
+-----------------------------------------------------+-------------------------------+----------------+
| `BitAnd`, `BitOr`, `BitXor`                         | `SameDomain`, `Full`          | E1, E2, E5, E8 |
+-----------------------------------------------------+-------------------------------+----------------+
| `Shr`, `UnboundedShr`                               | `Shift`, `SameDomain`, `Full` | E1, E2, E6, E8 |
+-----------------------------------------------------+-------------------------------+----------------+
| `Neg`, `Not`, `Abs`, `Isqrt`                        | `Unary`                       | E1, E2, E7, E8 |
+-----------------------------------------------------+-------------------------------+----------------+

`Within` proofs (ADR 0026), packed window proofs (ADR 0029) and the `refine` subset check (ADR 0006) rest on E9-E11;
`next`'s skipped validation (ADR 0014) on E12; the obligations on E13 and E14; eligibility on E15.

### Prover verification

A wrong verdict is undefined behavior under the default `unsafe_code = allow` (ADR 0011), so the prover is verified once
in typekin's own tests (`typekin-macros/src/ztests/unit/t_domain_prover.rs`), as rustc is, rather than trusted or
rechecked per consumer. `closure::analyze` takes the subject's type per pointer width (`IntTy::of(signed, bits)`, any
width 1..=128). A reference evaluator on Rust's own `i128`/`u128` arithmetic, never `Int`, is pinned value by value to
Rust's `u8`/`i8` operations and to `eval` at every width 1..=8 and on edge samples of 64- and 128-bit types. The sweeps
check every verdict against it, for every operation, policy and right-hand side (96 combinations): `Proven` on every
operand pair, `Refuted` as a real counterexample. The fast set covers every interval and every union of two intervals of
4-bit types, every interval of pointer-sized types at 4, 5 and 6 bits, and 150 sampled domains per 64-/128-bit and
pointer-sized (16/32/64) type; the slow set (ADR 0039) every interval of 5-, 6- and 8-bit types, every union of two
intervals of 5-bit types, pointer-sized unions at 4, 5 and 6 bits, and 3000 sampled domains per 64-/128-bit type
(splitmix64 with fixed seeds; ends near the bounds, zero and powers of two; operands near interval ends and quarters).
The facts the `unsafe` forms assume are checked as well: `fits_in` (U3) on every domain of 4-bit types and every 5-bit
interval, and on a written corpus over `u8`, `i8`, `u16` and `i16` at every value, that the prover's intervals agree
with membership, the hull holds every accepted value (U1) and the untyped zero probe agrees with membership (U2). No
counterexample was found. Negative controls (a dropped mask in `bitor_hull`, `<=` for `<` in `rem_hull`, a dropped lower
bound in `fits_in`) each made the sweeps fail.

### Regression tests

The exhaustive 8-bit soundness sweeps against Rust's own operations (with boundary samples for `u128`/`i128`) in
`t_domain_closure.rs`, including domains with holes and lenses (`SHAPED`), and the form differential tests stay as
regression checks; they are not the evidence. `t_proof.rs` checks proven and unproven expansions, the budget, the
obligations, the U3 tokens, and the `prove` diagnostics (a wide lens domain's proof, a hole's counterexample);
`test_domain.rs` uses `prove` lists over a lens domain and a domain with a hole.

### Structural `signum`

`signum` of an `i32` with `domain = -1..=1`, measured as ADR 0004's closed float forwards are
(`xscript/select_asm/count.py`, probe `sign_signum`: x86_64-unknown-linux-gnu, rustc 1.102.0-nightly (cb1dc3302
2026-12-11), `--release`, opt-level 3, `codegen-units = 1`, one deterministic build each, before `wt/base10`
(`3a7f03d`)): 2 instructions before and after. LLVM already drops the check from the result's range, so release code
gains nothing; the gain is that the forward exists under `checked`, and its correctness rests on the sweeps
(`t_domain_prover.rs`, `facts::signum_closed_holds_on_every_value`).

## Rejected alternatives

- **Letting LLVM find closure from `assert_unchecked(valid(raw))` on every field read.** LLVM learns one interval plus
  single excluded values and nothing at opt-level 0, so holes, `mul`, callbacks and closure under an operation stay
  typekin's (ADR 0012), and the "Cannot fail validation" line and `prove` need typekin to know. The assumptions typekin
  does emit, and the answers to their objections, are ADR 0011's.
- **Always validating (no proofs).** Leaves the measured redundant compare-and-panic on operations that cannot fail.
- **Dropping the check entirely on proven paths.** The `debug_assert!` stays as a safety net for analyzer bugs, as std
  debug-checks unchecked preconditions; it is free in release.
- **One proof per operator, or per single width.** Per right-hand side because "`Percent / Percent` may be proven while
  `Percent / u8` is not"; every width as the same rule as domain folding and zero probes.
- **`proven` on only for `u8`/`i8`, opt-in for wider integers (`with = proven`).** Implemented in `5d14cb7` and replaced
  by the budget; no reason was recorded for it. The measurements nearby concern value counts (`Within`'s rustc-side
  enumeration, ADR 0026), and the soundness sweeps are exhaustive only for `u8` and `i8`. An interval proof's cost grows
  with the interval count, which the budget bounds, not with the width.
- **Eligibility by the plain interval shape only.** A domain that is not a union of plain intervals on the value
  (`..=10 & !{5}`, lens atoms, `with = non_zero`'s `!= 0`) was ineligible even where its exact value set is such a
  union, so users wrote `1..` instead of `with = non_zero`. E15 reads the exact set where the form has modulus 1.
- **Testing or a solver instead of lemmas.** Decided against: every rule gets a written lemma; the verification above
  checks the code against Rust's arithmetic on the widths and domains it covers and proves nothing past them.
- **`prove` enabling or changing emission.** `prove` states a promise to readers; whether an operation skips validation
  is the proof's answer alone, so listing an operation never changes the generated code.
- **Float proofs.** Rounding, NaN and signed zeros need directed-rounding interval arithmetic; a separate design.
  `prove` and `proven` on floats are errors.
- **Cross-type proofs in the macro.** The macro sees one type. `Within` does them with rustc-evaluated const proofs (ADR
  0026).
- **`prove` entries named by the operator flags (`math_div`).** The operator flags are preset flags the profiles set
  (ADR 0014), named nowhere in the configuration; the `core::ops` method names the operator as Rust does, beside the
  integer `core_*` method names.
- **Proofs that remove typekin's prechecks of rustc's checks.** A configuration in which typekin prechecked what rustc
  checks (division by zero, `MIN / -1`, the panics of `ilog2`, `isqrt` and `next_power_of_two`) in every build let a
  proof remove those prechecks, and under `unsafe_code = allow` assume a proven divisor nonzero. With rustc's checks
  left to rustc (ADR 0009), typekin adds no such precheck, so there is nothing for a proof to remove.

## Consequences

- A wrong proof (an analyzer bug) breaks the domain invariant: under the default `unsafe_code = allow` it is undefined
  behavior (ADR 0011), and under `unsafe_code = deny` it stores an invalid but defined value (or panics at an enum- or
  `NonZero`-storage write, whose test runs in every build). Keep every rule a sound over-approximation with a written
  lemma, keep the prover's verification and the exhaustive `u8`/`i8` sweeps, and keep `_proven`'s `debug_assert!`.
- More operations construct through `_proven` and carry the doc line as eligibility widens; values, layout and
  signatures never depend on a proof.
