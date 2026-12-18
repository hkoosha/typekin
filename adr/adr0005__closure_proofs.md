# ADR 0005: Closure proofs

- Status: Accepted (implemented); the 2026-12-17 revision (the enumeration engine in `typekin-proof`, closure proofs in
  every expansion mode): Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-13: congruences, known bits, `<<`, the work budget and widening; 2026-12-14:
  enumeration over callbacks, the Phase 11 measurements; 2026-12-17: the enumeration engine compiled once in
  `typekin-proof`, closure proofs in every expansion mode)
- Related: `typekin-macros/src/domain/closure.rs` (`ResolvedDomain::closure`, `analyze`, `closure_form`, `fits`,
  `fits_in`, `excludes_in`, `successor_closed`, `EVIDENCE`, `Rule`, `Congruence`, `Part`, `KnownBits`, `widened`,
  `shl_hull`), `typekin-macros/src/domain/within.rs` (`Shape`, `sample`, `ResolvedDomain::values`, `Form::contains`,
  `MAX_EVALUATIONS`, `MAX_PIECES`), `typekin-macros/src/domain/within_const.rs` (the closure part:
  `__typekin_within_closed`, `__typekin_within_row`), `typekin-macros/src/integral/proof.rs` (`closure_policy`,
  `proofs_available`, `proven`, `proof_work`, `obligation`, `slot_proven`, `proof_doc`, `check_prove`, `prove_target`,
  `op_closure`, `DEFAULT_WORK`, `MAX_WORK`, `Enumeration`, `enumerable`, `plan_enumerations`, `make_closure_proofs`),
  `typekin-macros/src/integral/compute.rs` (`panicking`, `check_free`, `unproven`), `typekin-macros/src/integral/cfg.rs`
  (`settle_proven`), `typekin-macros/src/integral/items.rs` (`make_proven`),
  `typekin-macros/src/zmachinery/zz_forward.rs` (`Structural`, the `proof` column of the integer group tables),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`ValidationCfg::neg_closed`, `abs_closed`),
  `typekin-macros/src/domain/int.rs` and `typekin-macros/src/domain/float.rs` (`symmetric`, `abs_closed`),
  `typekin-macros/src/ztests/unit/t_domain_closure.rs`, `typekin-macros/src/ztests/unit/t_domain_prover.rs`,
  `typekin-macros/src/ztests/unit/t_proof.rs`, `typekin-macros/src/ztests/e2e/test_domain.rs`,
  `typekin-macros/src/ztests/e2e/test_compile_fail.rs` (`prove_enumeration`),
  `typekin-macros/src/ztests/e2e/test_miri.rs`, `typekin-macros/examples/my_proven.rs`, `xscript/select_asm/count.py`,
  `xscript/select_asm/phase11.py`, `xscript/macro_cost_bench/bench.py`, README "The Catch"; ADR 0002 (domain), ADR 0003
  (pointer widths), ADR 0006 (`refine`), ADR 0008 (`checked`), ADR 0009 (rustc's checks), ADR 0011 (`unsafe_code`), ADR
  0014 (overlays, `next`), ADR 0016 (`saturating`), ADR 0020 (slots), ADR 0021 (checked forms), ADR 0026 (`Within`), ADR
  0029 (packed), ADR 0041 (expansion modes)

## Context

`Percent(u8)` with `domain = ..=100`: `Percent / Percent`, `%` and `midpoint` can never leave the domain, yet the
assembly still had a redundant `cmpb $101 … panic_fmt`. LLVM folds simple ranges but cannot see a general `domain`.
Something has to know that the result is in range.

## Decision

### What a proof decides

- typekin proves closure itself at expansion time: interval, congruence and known-bits arithmetic over the domain's
  exact form. For an operation, a right-hand side and an overflow policy, `ResolvedDomain::closure` answers `Proven`
  (every result of valid operands is valid at every pointer width), `Refuted` (a counterexample), `Unknown` (the hull of
  reachable results), or `Ineligible` (the first atom without a form).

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
  | `int`, the wrapping overlays; bit operators and `!` always                         | `Wrapping`   |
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
  results cover both. The `saturating` overlay's operators clamp into the domain and build through `_proven` by
  construction (ADR 0016).

- Not proven: `pow` and the `ilog*` results. Shift amounts and `pow` exponents are raw: no obligation is ever proven
  about them. `<<` (`Shl`, `UnboundedShl`) is proven since 2026-12-13, mostly by known bits (E24, E25): `mul(16)` stays
  `mul(16)` under `<<`.

- Proofs that choose `_proven` or remove checks read the accepted domain; the doc lines and `prove` read the API domain
  (ADR 0006).

### Eligibility

- Integer wrappers only, validated by their domain alone: no `valid` callbacks (opaque to proofs; any callback blocks
  them, except for the `prove` entries rustc enumerates, below), and not under the `checked` overlay. There every result
  is validated (ADR 0008), and `proven`, `max_proof_budget` and `prove` are errors
  (`` the `checked` overlay validates every result and takes no closure proofs ``, and for `prove`
  `` … takes no `prove` ``).
- The domain's values must have a form at every width (`domain::within`, E10): residue classes modulo one modulus, each
  a union of ranges. `ResolvedDomain::closure_form` reads plain intervals on the value as a form of modulus 1 (any
  number of them), else the sampled exact form `ResolvedDomain::values(width)` (E15, E16). Holes, lenses with
  breakpoints, `ilog2`, and periodic atoms (`mul`, `!mul`, `rem_euclid`, `trailing_zeros`) are eligible (decided
  2026-12-13, Phase 11.1; before, every modulus other than 1 was ineligible). Lenses without a shape (`count_ones`) and
  forms over the caps (`MAX_MODULUS`, `MAX_EVALUATIONS`, `MAX_PIECES`) are ineligible, reported with the first atom that
  has no form.
- **One owner.** Every reader of the domain's values takes them from `closure_form`: closure proofs, the obligations
  (`fits`, `excludes_in`), `next`'s `successor_closed` (ADR 0014), and `signum`'s `signum_closed`.

### Evidence requirement

- Proofs need formal evidence; tests serve only as regression checks. Each rule has a written lemma over the exact
  integers, with the per-width bounds as parameters (E1-E27 below); no solver or model checker is involved.
- Every `EVIDENCE` row names its rule (`Rule::Intervals`, `Congruences`, `KnownBits`) and the `ClosureOp` × `Policy` ×
  `Rhs` combinations its lemmas cover. Only combinations with an `Intervals` row may return `Closure::Proven`; a result
  gets a congruence or known bits only where a `Congruences` or `KnownBits` row covers the question, and is otherwise
  left without. Every combination the prover asks has an `Intervals` row: a unit test (`t_domain_closure.rs`) enumerates
  them from the operators' closure questions (`op_closure`) and the `core_int` rows' proofs, and `closure` asserts it
  (decided 2026-12-12; the `Closure::Unevidenced` answer it replaced was unreachable).

### Budget and the `proven` flag

- `proven` is on by default for every integer width. A proof's cost is bounded by work, not refused by size (decided
  2026-12-13, Phase 11.3, replacing Q11's interval budget of 8 and 16): at most `DEFAULT_WORK` = 64 operand part pairs
  per width, or `MAX_WORK` = 256 with `with = max_proof_budget` or `prove = [...]`. A same-type right-hand side ranges
  over the domain too, so its operands keep at most 8 (16) parts; any other right-hand side, 64 (256). An operand of
  more parts is widened (E27): its nearest pieces merge until it fits, and the results are still checked against the
  exact domain, so widening only weakens a proof. Everything the old budget of 8 (16) intervals accepted fits without
  widening. A form of more than `MAX_PIECES` = 256 pieces (a roster or many intervals written out) gets no proof and
  only the counterexample search, which keeps its cost near the domain's own analysis.
- `without = proven` turns proofs off. `prove` beside it is an error
  (`` `prove` needs closure proofs; remove `without = proven` ``), and so is `with = max_proof_budget`.

### Obligations: checks a proof removes

Where typekin itself checks first (the checked arithmetic of `sequential` and `counter`), outside the `checked` overlay,
with `proven` on (`Maker::obligation`, at the proof's work), a proof also removes the checks the domain makes impossible
(`check_free`). rustc's own checks (overflow under `overflow-checks`, `/ 0`, `MIN / -1`, the panics of the forwards)
stay rustc's (ADR 0009): typekin adds no check of its own there for a proof to remove. Each obligation holds at every
pointer width for valid operands:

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
  with a counterexample, the reachable results, the blocking atom, or the missing evidence. Over a domain it
  **only checks**: emission never consults it, so `prove` cannot change which `_proven` paths typekin's proofs open.
  Over `valid` callbacks it is the opt-in to enumeration (below), the one place where listing an entry changes emission.
  It raises the work like `max_proof_budget`.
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
integer nor a friend, no domain, `valid` callbacks that rustc cannot enumerate (with what enumeration needs:
`` …; enumeration proves them on `u8` and `i8` types only `` or
`` …; enumeration needs them in constants, under `konst = stable` or `nightly` ``), the `checked` overlay, a float type
(`closure proofs support integer wrappers only`).

### Enumeration over callbacks

`valid` callbacks are opaque to typekin, but rustc can run them: on an 8-bit type it checks a listed entry against every
operand (decided 2026-12-14, Phase 11.4).

- **Only for `prove` entries.** The macro cannot see a constant's result, and a constant either compiles or fails the
  build, so enumerating every operation would turn each one that is not closed into a compile error.

- **Eligibility** (`Maker::enumerable`): a `u8` or `i8` wrapper owning its value field (`Cfg::owns_value`), validated
  with `valid` callbacks that run in constants (`validation_konst`: under `konst = stable` or `nightly`; its domain then
  carries a 256-entry table, ADR 0026), with or without a `domain`, without `refine` and the `checked` overlay, with
  `proven` on. The entry is checked as above (a generated operation, a right-hand side the operator's friend slot
  takes); a domain alone stays typekin's to prove.

- **Emission** (`make_closure_proofs`): one hidden associated constant per entry (`__TYPEKIN_CLOSURE_PROOF_{n}`; an
  operation, right-hand side and policy once), which calls the engine's `closed` on the type's own table (written from
  its own expansion, not read back through its trait) with the operation, the policy of the overlay's arithmetic (as the
  closure question asks it), and the right operands of the entry. It fails with the first valid operand whose result
  validation rejects, in ADR 0007's format, through the message helper `refute_pair`:

  ``` text
  Small + Small not closed: result rejected by is_small: 1 + 100 = 101
  ```

  A non-generic type forces each constant during `cargo check` (`ekran_within`), a generic one in every constructor
  (`forced_proofs`, as `refine`'s proof).

- **The engine is compiled once** (revised 2026-12-17). It lives beside the `Within` subset check in the crate
  `typekin-proof` (module `within`: `closed`, `Op`, `Policy`, `Operand`, `refute_pair`), which every expansion mode
  depends on at compile time only (ADR 0041); emitted code calls it as `::typekin::proof::within::closed` (or through
  `{external_path}::proof`) and no expansion carries engine text. `typekin-macros` imports the same functions, so the unit
  sweeps (`t_domain_closure.rs`, `t_domain_prover.rs`) check the code that runs in the constants. Messages stay
  byte-identical (ADR 0007). Until 2026-12-17 the engine was emitted privately into each type (`domain/within_const.rs`,
  `__typekin_within_closed`, `__typekin_within_row`, `__typekin_within_refute_pair`), and a `facet` type imported it from
  `typekin::facet::within`.

- **Use.** `Maker::proven` answers yes for every question an entry covers (E29), so the operation builds through
  `_proven` (with its `debug_assert!`) through the same `slot_proven`, `core_fwd_closed` and `has_proven` as typekin's
  proofs, and carries the doc line below. Other operations of the type still validate.

``` rust
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(valid = is_even, prove = [add, mul, bitand(u8), shl])]
pub struct Even(u8);
```

### Documentation

- Proven items carry the doc line "Cannot fail validation: every result lies in the type's domain." The line sits on the
  wrapper's own items, so it names neither the type nor the domain expression or proof method. The proof must also hold
  over the API domain (ADR 0006). This applies equally to enumerated entries, shifts and shift assignments.

### Every expansion mode

Closure proofs (`proven`, `prove`, `check_free`, structural `Neg`/`abs`, enumeration) need nothing at run time and only
`typekin-proof` at compile time, so the inline mode (`without = external`), the default, and `konst = nightly` all have
them (ADR 0041). The proven value and the `_proven` path are the same in each; only where a forward is placed differs.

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
  or when every result part lies in the domain's exact form (E21). If each result part contains every value the
  operation yields on its part pair (E3-E8, E17-E26), every yielded value lies in `D`.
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
  the form holds exactly the domain's values at that width, as a domain written as plain intervals does. E12, E13 and
  E14 take the domain only through its form and its membership, so they hold for it unchanged.

#### Congruences (Phase 11.1)

A congruence `(m, x)` says every value `v` of a part has `v ≡ x (mod m)`; `m = 0` says `v = x` (`Congruence::Exact`),
`m = 1` says nothing (`ANY`). Any member serves as `x`.

- **E16 (parts).** A piece `(r, lo, hi)` of a form of modulus `m` is the part `[lo, hi]` with congruence `(m, r)`; its
  ends are members. `Part::new` tightens any range to the first and last member of its class in it (`first_member`,
  `last_member`), which drops no member, and a part of one member is exact. Splitting a part at zero (E1) keeps its
  class. The divisor part `[0, h]` becomes the members from 1, as E3 requires.
- **E17 (`+`, `-`).** `a = x₁ + m₁s`, `b = x₂ + m₂t`, so `a ± b = (x₁ ± x₂) + m₁s ± m₂t ≡ x₁ ± x₂ (mod gcd(m₁, m₂))`,
  with `gcd(0, m) = m`.
- **E18 (`*`).** `ab = x₁x₂ + x₁m₂t + x₂m₁s + m₁m₂st`; each term past the first is a multiple of
  `g = gcd(m₁m₂, m₁x₂, m₂x₁)`, so `ab ≡ x₁x₂ (mod g)`, for any members `x₁`, `x₂`. A product that overflows `u128` gives
  `ANY`, which is weaker.
- **E19 (`* k`).** An exact `b = k` is `(0, k)`: E18 gives `g = gcd(0, m₁k, 0) = m₁·|k|`, `ab ≡ x₁k (mod m₁|k|)`.
- **E20 (policy).** E8 maps the hull; the class follows. Results inside `T` are the exact ones and keep it. Under
  `Checked`, the results outside `T` yield nothing. Under `Saturating` they become `m` or `M`, which join as exact
  parts. Under `Wrapping` a wrapped result is the exact one minus a multiple of `2^n`, so it keeps the class when `m`
  divides `2^n` (a power of two up to it), and is `ANY` otherwise; a wrapping hull covers all of `T`.
- **E21 (result check).** A result part, `[lo, hi]` in its class, is valid when every member lies in the domain's exact
  form. Ends that are no members refute it, as do members probed inside it; a plain range inside one piece of a form of
  modulus 1 lies in it; otherwise the subset check of `Within` proofs decides (E11), with the part as a one-piece form.
  Every other operation gives `ANY`, which every value satisfies.

#### Known bits (Phase 11.2)

- **E22 (bits of a part).** Over a sign-homogeneous part the two's-complement patterns are ordered as the values, so
  every value agrees with both ends above the highest bit where their patterns differ; a class whose modulus `2^t`
  divides fixes the low `t` bits to its residue's. `KnownBits::of` takes both.
- **E23 (`&`, `|`, `^`).** Bit by bit: `a & b` is set where both are and clear where either is; `a | b` is set where
  either is and clear where both are; `a ^ b` is known where both are, as their exclusive or.
- **E24 (shifts).** For an amount `s ≤ n`: `>>` moves every known bit down `s` places and fills the top `s` with the
  sign bit (signed; known where the sign bit is) or zeros (unsigned); `<<` moves them up, losing those past `n`, and
  fills the low `s` with zeros. Over the effective amounts of E6 (which include 0, the exact operand), a bit is known
  where every amount knows it alike (`join`).
- **E25 (left-shift hull).** For a sign-homogeneous `[lo, hi]` and amounts `[s₁, s₂]`: where every `x·2^s` lies in `T`,
  no bit is lost and no sign changes, so `x << s = x·2^s`, monotone in `x` and, by the sign, in `s`: the hull is
  `[lo·2^s₁, hi·2^s₂]` for `x ≥ 0` and `[lo·2^s₂, hi·2^s₁]` for `x < 0`. Otherwise it is all of `T`.
- **E26 (bits to a part).** The values with known bits `(zeros, ones)` lie between `ones` and `ones | unknown` where the
  sign bit is known (the patterns order as the values), and between the negative `ones | sign` and the non-negative
  `(ones | unknown) & !sign` where it is not; they share the class of the `t` lowest bits, all known, modulo `2^t`. A
  result part is narrowed to that hull and, where it has no class, takes this one.

#### Widening (Phase 11.3)

- **E27 (merging parts).** Two parts merge into their hull with the congruence `(gcd(m₁, m₂, x₁ - x₂), x₁)`: every
  member of either lies in it, since `g` divides `m₁` and `m₂` and `x₂ ≡ x₁ (mod g)`. `widened` merges the parts sorted
  by `lo` across their smallest gaps (overlapping ones first) until at most `count` remain. Every operand value lies in
  a widened part, so every result of valid operands lies in a result part (E3-E8, E17-E26), and the check against the
  exact form (E21) stays sound: widening only loses proofs. The counterexample search reads the exact form.

#### Enumeration (Phase 11.4)

- **E28 (exhaustion).** For a `u8` or `i8` type `T`, entry `i` of `WITHIN_TABLE` is the type's validation (its domain,
  then its callbacks, as `try_make` runs them) of the raw value `i` (unsigned) or `i - 128` (signed), evaluated by
  rustc; a `const fn` of an integer gives the same answer in a constant as at run time. `__typekin_within_closed` visits
  every valid left operand with every right operand of the entry: the valid values (`SameDomain`), every value of `T`
  (`Full`, which holds every primitive or friend right operand, since friends convert into `T`'s values), or the amounts
  `0..=8` (`Shift`): `Wrapping` takes an amount modulo 8, `Checked` and `Saturating` yield nothing from 8 up, and the
  unbounded shifts treat every amount from 8 up as 8, so these stand for every `u32` amount. `__typekin_within_row`
  computes each pair's exact result in `i32` (8-bit operands keep every result within `2^16`, so no `i32` operation
  overflows; `/` and `%` truncate and `div_euclid` and `rem_euclid` are Euclidean, as in `T`), then `eval`'s semantics
  of the policy: inside `T` the exact result under every policy; outside it nothing (`Checked`), the result modulo `2^8`
  (`Wrapping`), or the nearest bound (`Saturating`). A zero divisor, `isqrt` of a negative, and under `Checked`
  `MIN % -1` and `MIN.rem_euclid(-1)` yield nothing; the bit operations, `!`, the shifts and `midpoint` stay in `T`. A
  pair that yields nothing stores nothing, as in the obligation above. When no visited pair's result is rejected, every
  result of valid operands is valid: the check is exhaustive over a finite set, so it proves the entry.
- **E29 (covered questions).** `Enumeration::covers`: an entry for `Full` also answers the `SameDomain` question (the
  valid values are values of `T`), and an entry under `Wrapping` also answers `Checked` (a checked result is the exact
  one inside `T`, which wrapping yields unchanged), which the operator's checked form and the `checked_*` forwards ask.
  An entry answers no other operation.

### Evidence table

`EVIDENCE` lists the combinations these lemmas cover. E8 and E20 map a result through each policy, so every row holds
under `Checked`, `Wrapping` and `Saturating`:

+---------------+------------------------------------------+----------------------+---------------------------+
| Rule          | `ClosureOp`                              | Right-hand sides     | Lemmas                    |
+===============+==========================================+======================+===========================+
| `Intervals`   | `Add`, `Sub`, `Mul`                      | `SameDomain`, `Full` | E1-E3, E8, E16, E21, E27  |
+---------------+------------------------------------------+----------------------+---------------------------+
| `Intervals`   | `Div`, `DivEuclid`, `Midpoint`           | `SameDomain`, `Full` | E1-E3, E8, E16, E21, E27  |
+---------------+------------------------------------------+----------------------+---------------------------+
| `Intervals`   | `Rem`, `RemEuclid`                       | `SameDomain`, `Full` | E1, E2, E4, E8, E16, E21  |
+---------------+------------------------------------------+----------------------+---------------------------+
| `Intervals`   | `BitAnd`, `BitOr`, `BitXor`              | `SameDomain`, `Full` | E1, E2, E5, E8, E16, E21  |
+---------------+------------------------------------------+----------------------+---------------------------+
| `Intervals`   | `Shr`, `UnboundedShr`                    | `Shift`              | E1, E2, E6, E8, E16, E21  |
+---------------+------------------------------------------+----------------------+---------------------------+
| `Intervals`   | `Shl`, `UnboundedShl`                    | `Shift`              | E1, E2, E6, E16, E21, E25 |
+---------------+------------------------------------------+----------------------+---------------------------+
| `Intervals`   | `Neg`, `Not`, `Abs`, `Isqrt`             | `Unary`              | E1, E2, E7, E8, E16, E21  |
+---------------+------------------------------------------+----------------------+---------------------------+
| `Congruences` | `Add`, `Sub`                             | `SameDomain`, `Full` | E17, E20                  |
+---------------+------------------------------------------+----------------------+---------------------------+
| `Congruences` | `Mul`                                    | `SameDomain`, `Full` | E18, E19, E20             |
+---------------+------------------------------------------+----------------------+---------------------------+
| `KnownBits`   | `BitAnd`, `BitOr`, `BitXor`              | `SameDomain`, `Full` | E22, E23, E26             |
+---------------+------------------------------------------+----------------------+---------------------------+
| `KnownBits`   | `Shr`, `UnboundedShr`                    | `Shift`              | E22, E24, E26             |
+---------------+------------------------------------------+----------------------+---------------------------+
| `KnownBits`   | `Shl`, `UnboundedShl`                    | `Shift`              | E22, E24, E26             |
+---------------+------------------------------------------+----------------------+---------------------------+

`Within` proofs (ADR 0026), packed window proofs (ADR 0029) and the `refine` subset check (ADR 0006) rest on E9-E11;
`next`'s skipped validation (ADR 0014) on E12; the obligations on E13, E14 and E27; eligibility on E15 and E16;
enumeration on E28 and E29.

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

Phase 11 (2026-12-13) extended it: the reference evaluator has `<<` (`checked_shl`, `wrapping_shl`, `unbounded_shl`,
pinned to Rust's `u8`/`i8`); the fast set adds every form of one residue class (moduli 2, 3, 4, 5, 8) of 4-bit types and
of pointer-sized types at 4, 5 and 6 bits, and every union of two intervals of 4-bit types widened to one part; the slow
set adds one-class forms of 5- and 6-bit types, two-class forms (moduli 2, 3, 4) of 4- and 5-bit types, and those
widened to one part; the wide sets draw one domain in three as one residue class (moduli 2 to 1000). The exhaustive
`u8`/`i8` sweeps of `t_domain_closure.rs` (every operand pair against Rust's operations) take `mul(3)`, `mul(4)`,
`mul(4) & 10..=200`, `..=100 & !mul(3)`, `{2} | mul(4)`, `rem_euclid(8) in {1, 5}`, `-64..=64 & mul(8)`, `!mul(2)` and
`{-3} | mul(6)`, and every shift test includes `<<`. Negative controls, each restored after: an add residue off by one
(24 failing tests), dropping E18's cross terms (15), a wrapped class kept for every modulus (12), the result check
ignoring the target's modulus (85), `&` setting a bit set in either (20), `|` clearing a bit clear in either (20), `^`
knowing a bit known in either (22), `<<` not moving bits (41), the highest differing bit counted as known (62), E25
ignoring overflow (16), an unknown sign bit ordered as a known one (11), the shift join keeping a bit either amount
knows, E27's join ignoring `x₁ - x₂`, and a merged part dropping its last piece's upper end (the widened sweeps fail for
the last three). A wrong sign fill of `>>` is no control: E24's join with amount 0, which is exact, discards it, so the
fill only adds precision.

Phase 11.4 (2026-12-14) adds the enumeration engine (`enumeration`): one operation of `__typekin_within_row` (the row of
a single right operand over a table that rejects every value, so every result is reported) against the reference
evaluator, for every operation and policy, every `u8` and `i8` left operand, every right operand and every shift amount
up to 40; and `__typekin_within_closed` against a pair-by-pair search, for every operation, kind of right operand and
policy, over the even `u8`, odd `i8`, `..=100` `u8`, power-of-two `u8` and all-valid `i8` tables and 8 sampled ones.
Negative controls, each restored after: `Checked` admitting the bound plus one (5 failing tests), the enumeration
skipping the first entry (3), `midpoint` rounding down (1), the amounts stopping below 8 (1), and `covers` answering
every right-hand side (`t_proof.rs`, 1).

### Regression tests

The exhaustive 8-bit soundness sweeps against Rust's own operations (with boundary samples for `u128`/`i128`) in
`t_domain_closure.rs`, including domains with holes, lenses and residue classes (`SHAPED`), and the form differential
tests stay as regression checks; they are not the evidence. `t_proof.rs` checks proven and unproven expansions, the work
budget and widening, the obligations, the U3 tokens, and the `prove` diagnostics; `test_domain.rs` uses `prove` lists
over a lens domain, a domain with a hole, multiples under checked and wrapping arithmetic (`mul(3)`, `mul(4)`), the bit
operators and `<<` on `mul(16)`, and a domain of 25 pieces; the emitted-code sweep (`test_proof_sweep.rs`) runs
`mul(4)`, `mul(3)` and `mul(2)` under `int`, `wrapping`, `sequential`, `circular` and `delta`. Enumerated entries over
callbacks run in `test_domain.rs` (even `u8`, odd `i8`, a `sequential`, a generic and a `facet` type),
`test_compile_fail.rs` (three refuted entries, a generic one where instantiated) and `test_miri.rs` (over `NonZero`
storage).

### Structural `signum`

`signum` of an `i32` with `domain = -1..=1`, measured as ADR 0004's closed float forwards are
(`xscript/select_asm/count.py`, probe `sign_signum`: x86_64-unknown-linux-gnu, rustc 1.102.0-nightly (cb1dc3302
2026-12-11), `--release`, opt-level 3, `codegen-units = 1`, one deterministic build each, before `wt/base10`
(`3a7f03d`)): 2 instructions before and after. LLVM already drops the check from the result's range, so release code
gains nothing; the gain is that the forward exists under `checked`, and its correctness rests on the sweeps
(`t_domain_prover.rs`, `facts::signum_closed_holds_on_every_value`).

### Phase 11 in release code

`+` on a `u32` with `domain = mul(4)`, and `&` and `<<` on a `u32` with `domain = mul(16)`, under the default `int`
overlay, measured as `signum` above (`xscript/select_asm/phase11.py`, which runs `count.py` of each snapshot with these
probes: x86_64-unknown-linux-gnu, rustc 1.102.0-nightly (a27f10be2 2026-12-13), `--release`, opt-level 3,
`codegen-units = 1`, function merging off, two deterministic builds each; before `33affcc`, after `2917270`), in
instructions:

+-----------------------+--------+-------+-------------+
| Probe                 | Before | After | Bare `u32`  |
+=======================+========+=======+=============+
| `a + b` on `mul(4)`   | 10     | 2     | 2           |
+-----------------------+--------+-------+-------------+
| `a & b` on `mul(16)`  | 10     | 3     | 3           |
+-----------------------+--------+-------+-------------+
| `a << s` on `mul(16)` | 11     | 4     | 4           |
+-----------------------+--------+-------+-------------+

Before, each result was validated: a `test` of the low bits and a branch to a cold `panic_fmt` call. After, the results
build through `_proven` (E17, E20; E22-E24), the same code as the operation on a bare `u32`. Unlike `signum`, LLVM does
not drop these checks itself, since nothing tells it the operands are multiples of 4 or 16; the proof alone removes
them.

### Expansion cost of Phase 11

`xscript/macro_cost_bench/bench.py`, best of 5 `cargo check` runs, the `macro_expand_crate` pass in seconds; rustc
1.102.0-nightly (fb83c26bd 2026-12-12), x86_64 Linux; "before" is the tree before Phase 11 (on top of `33affcc`),
"after" the Phase 11 tree. `mul60` (60 `domain = mul(3) & ..=N`) and `intervals200` (10 domains of 200 intervals) are
new shapes.

+--------------+--------+-------+
| Case         | Before | After |
+==============+========+=======+
| u32v100      | 0.724  | 0.741 |
+--------------+--------+-------+
| range60      | 0.433  | 0.445 |
+--------------+--------+-------+
| hole100      | 0.719  | 0.743 |
+--------------+--------+-------+
| mul60        | 0.413  | 0.445 |
+--------------+--------+-------+
| lens60       | 0.449  | 0.636 |
+--------------+--------+-------+
| intervals200 | 0.160  | 0.254 |
+--------------+--------+-------+
| roster2000   | 0.044  | 0.050 |
+--------------+--------+-------+
| roster8000   | 0.158  | 0.174 |
+--------------+--------+-------+

`lens60` and `intervals200` now run proofs that were not attempted before (a modulus of 1000 was ineligible, 200
intervals over the budget); the work budget bounds that cost per operation. A first version cost up to 6× on the
rosters; three measures brought them back: one verdict for widths of the same type and form (every fixed-width type),
cheap refutations by membership before the subset walk, and no proof above `MAX_PIECES` pieces.

The remaining cost was accepted (decided 2026-12-14): about 3 ms per `lens60` type and 9 ms per `intervals200` type, for
proofs those shapes did not get before, bounded by the work budget. Not taken: a cheaper per-result subset walk
(untried), counting the target's pieces in the budget, or a lower `MAX_PIECES`; the last two give up these proofs.

### Compile cost of enumeration

`xscript/macro_cost_bench/bench.py`, cases `enum20` and `enum20prove` (20 `u8` types with `valid = is_even`, without and
with `prove = [add, sub, mul, bitand, bitor, bitxor, shl]`: 140 entries of 128 × 128 operand pairs), best of 5, in
seconds; rustc 1.102.0-nightly (a27f10be2 2026-12-13), x86_64 Linux:

+-------------+------------+------------------------+
| Case        | `check`    | `macro_expand_crate`   |
+=============+============+========================+
| enum20      | 0.373      | 0.123                  |
+-------------+------------+------------------------+
| enum20prove | 4.984      | 0.164                  |
+-------------+------------+------------------------+

One entry costs about 33 ms of const evaluation; the worst case, 255 valid values against every `u8` right operand (65
280 pairs), about 0.25 s. A first version that called a per-pair function cost 62 ms per entry; the row function (one
call per left operand, the right operands collected once) halved it.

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
  enumeration, ADR 0026), and the soundness sweeps are exhaustive only for `u8` and `i8`. A proof's cost grows with its
  operand parts, which the work budget bounds, not with the width.
- **A budget of intervals that refuses (Q11: 8, or 16 with `max_proof_budget`).** Replaced 2026-12-13: a domain of 9
  intervals got no proof at all, though merging its operands loses little; a work budget with widening (E27) proves what
  fits and degrades gradually.
- **Eligibility by the plain interval shape only, then by forms of modulus 1.** A domain that is not a union of plain
  intervals on the value (`..=10 & !{5}`, lens atoms, `with = non_zero`'s `!= 0`) was ineligible even where its exact
  value set is such a union; E15 read the exact set where the form has modulus 1, and since Phase 11.1 every form is
  read with its classes (E16-E21).
- **Testing or a solver instead of lemmas.** Decided against: every rule gets a written lemma; the verification above
  checks the code against Rust's arithmetic on the widths and domains it covers and proves nothing past them.
  Enumeration (E28) is no test: it checks every operand of an 8-bit type, so it proves the entry it checks (amended
  2026-12-14).
- **`prove` enabling or changing emission.** Over a domain, `prove` states a promise to readers; whether an operation
  skips validation is the proof's answer alone, so listing an operation never changes the generated code. Over callbacks
  nothing else can opt in to a constant that may fail the build, so listing an entry is what enumerates it and what lets
  it skip validation (amended 2026-12-14).
- **Enumerating every operation of a callback type.** A constant that fails fails the build, and most operations of a
  callback type are not closed; only the user can say which ones are.
- **Enumerating wider types.** A 16-bit type has `2^32` operand pairs, far beyond a constant's reasonable cost (33 ms
  for 2^14 pairs, above).
- **Float closure proofs.** Rounding, NaN and signed zeros need directed-rounding interval arithmetic; a separate
  design. `prove` and `proven` on floats are errors.
- **Cross-type proofs in the macro.** The macro sees one type. `Within` does them with rustc-evaluated const proofs (ADR
  0026).
- **`prove` entries named by the operator flags (`math_div`).** The operator flags are preset flags the overlays set
  (ADR 0014), named nowhere in the configuration; the `core::ops` method names the operator as Rust does, beside the
  integer `core_*` method names.
- **Proofs that remove typekin's prechecks of rustc's checks.** A configuration in which typekin prechecked what rustc
  checks (division by zero, `MIN / -1`, the panics of `ilog2`, `isqrt` and `next_power_of_two`) in every build let a
  proof remove those prechecks, and under `unsafe_code = allow` assume a proven divisor nonzero. With rustc's checks
  left to rustc (ADR 0009), typekin adds no such precheck, so there is nothing for a proof to remove.
- **The enumeration engine emitted into every type, or rendered into `typekin-facet`** (`facet::within`, until 2026-12-17;
  superseded). The same text was compiled per target, its locals needed `__` names to survive caller globs, and the
  inline output could not share it; `typekin-proof` holds one compiled copy for every mode (ADR 0026, ADR 0041).

## Consequences

- A wrong proof (an analyzer bug) breaks the domain invariant: under the default `unsafe_code = allow` it is undefined
  behavior (ADR 0011), and under `unsafe_code = deny` it stores an invalid but defined value (or panics at an enum- or
  `NonZero`-storage write, whose test runs in every build). Keep every rule a sound over-approximation with a written
  lemma, keep the prover's verification and the exhaustive `u8`/`i8` sweeps, and keep `_proven`'s `debug_assert!`.
- More operations construct through `_proven` and carry the doc line as eligibility widens; values, layout and
  signatures never depend on a proof.
