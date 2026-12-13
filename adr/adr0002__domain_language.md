# ADR 0002: The `domain` language

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12)
- Related: `typekin-macros/src/domain/syntax.rs` (the EBNF module doc, the parser), `typekin-macros/src/domain/int.rs`
  (typing, folding, normalization N1-N8, exact evaluation, emission; `LensKind::Ilog2`, `ilog2_preimage`, `check_sign`),
  `typekin-macros/src/domain/float.rs`, `typekin-macros/src/zmachinery/zz_lib.rs` (`ValidationCfg::emit`,
  `ValidationCfg::resolve`, `ValidationCfg::domain_excludes_zero`, `set`), `typekin-macros/src/zmachinery/zz_forward.rs`
  (the `lens` column of the integer group tables (`CORE_BITS`, `CORE_MATH`), `CORE_FLOAT`, `FLOAT_MATH`, the `ilog2`
  row; `INT_TABLES`, `domain_functions`), `typekin-macros/src/zmachinery/zz_values.rs` (`Int`),
  `typekin-macros/src/ztests/unit/t_domain.rs`, README "Validation"; ADR 0003 (pointer widths), ADR 0004 (float
  domains), ADR 0005 (closure proofs), ADR 0006 (`refine`), ADR 0012 (`NonZero` storage), ADR 0030 (text), ADR 0034
  (literal macros)

## Context

`domain` states which values of the field's type are valid. typekin must evaluate it at expansion time: to merge ranges,
to probe for zero (which decides `NonZero` storage), to prove closure, and to compare two domains (`Within`, `refine`).
The emitted check must cost no more than the hand-written one. The notation has to read like what it means and must not
prevent any of that analysis.

## Decision

### The language

- The domain is a set expression with no variable: `domain = (1..12 | 87..) & !{10} & !mul(3)`. The atoms are Rust
  ranges, rosters `{…}`, multiples `mul(c)`, predicates (`is_power_of_two`, `is_nan`), and images `lens in S` /
  `lens !in S`, e.g. `abs in ..=1000` or `rem_euclid(16) in {3}`. The operators are `|`, `&` and `!` (complement within
  the type), the operators `HashSet` already uses.

- There are no comparisons and no arithmetic. `>c` is written `c.. & !{c}`, and a lone value needs braces: `{5}`
  (`a value alone is not a set; write it as {…}`). There is no difference operator; write `& !{…}`.

- Constants are literals (an integer suffix must name the operand type), `<prim>::MIN`/`MAX` of the operand's own type,
  optionally negated (`u32::MAX` is accepted, a bare `MAX` is not), and float constants (`f64::INFINITY`,
  `f64::consts::PI`; never `NAN`). User constants, parenthesized constants (`(1)..5`:
  `constants take no parentheses; write 1..5`) and arithmetic (`1..10 - 2`:
  `need a constant; arithmetic is not supported`) are errors. A lens's result type types its constants: `abs` on `i32`
  yields `u32`, `ilog2` yields `u32` on every type. Divisors (`mul`, `rem_euclid`, `div_euclid`) are at least 2.

- Precedence: `&` binds tighter than `|`, as in Rust and in logic. That is the only precedence rule; every other
  ambiguity is an error that asks for parentheses.

- Parentheses nest at most 64 levels deep (`parentheses nest deeper than 64 levels; flatten the domain`): every stage
  recurses per level. A run of `!` is read as a loop and cancels in pairs, so its length is not limited.

- An `in` set is one value-unary. `|` or `&` right after it is an error, because it could extend either the image's
  values or the surrounding set:

  ``` text
  error: ambiguous `|` after `abs in ..5`; write `abs in (..5 | …)` to extend the function's results, or
         `(abs in ..5) | …` to combine sets
  ```

  `!` before a `closed` operand is unambiguous, so `!1..5`, `!{0} & 5..` and `{0} | abs in 5..10` need no parentheses. A
  leading `!` before an image is rejected: `` a leading `!` reads as complementing `abs`; write `abs !in ..3` ``.

- Lenses and predicates are a whitelist of pure, total functions: the rows of `CORE_BITS`, `CORE_MATH`, `CORE_FLOAT` and
  `FLOAT_MATH` whose `lens` column admits them, so the forwards and the domain share one table, and an unknown name
  lists them. For integers: `abs` (signed only: `abs on u8 is the identity; remove it`), `unsigned_abs`, `abs_diff(c)`,
  `signum`, `count_ones`, `count_zeros`, `leading_zeros`, `trailing_zeros`, `leading_ones`, `trailing_ones`,
  `rem_euclid(c)`, `div_euclid(c)`, `isqrt` and `ilog2` (unsigned only: `ilog2 requires an unsigned operand`; `ilog2`
  has no value at zero, but typing removes it before anything would call it, see Resolution), and the predicates
  `is_power_of_two` (unsigned), `is_positive`, `is_negative` (signed). `pow`, `ilog`, `ilog10`, signed `isqrt`,
  `checked_*`/`wrapping_*`/`saturating_*`, `powi`, transcendentals and arbitrary calls are rejected; use `valid = path`.
  The float atoms and lenses are ADR 0004's.

- The grammar is an EBNF in the `//!` module doc of `domain/syntax.rs`. It is the source of truth; the "In plain words"
  section after it may lag behind.

### Resolution

- Parsing is syntax only. The value type is known later: `resolve` (`Domain::resolve_as`) types the constants, folds
  them per pointer width (ADR 0003), normalizes, and emits one expression or a per-width `cfg` block. A constant outside
  its operand type at every pointer width is an error at the constant (`300 does not fit u8`; after a lens,
  `1000 does not fit u8, which abs yields here`), so on a fixed-width type every out-of-range constant is; a `usize` or
  `isize` constant outside the type at only some widths folds there (`..=70_000` on `usize` admits every value at 16
  bits). Lens arguments must fit at every width (`100_000 does not fit 16-bit isize`). Integer bounds are stored as sign
  and magnitude over `u128` (`Int::{Negative, NonNegative}`): `i128` cannot represent `u128::MAX`, and `u128` cannot
  store a negative value.
- Normalization never adds a comparison. N3 sorts and merges overlapping or adjacent intervals per operand, N4
  intersects them, N5 drops bounds at or beyond the type's limits (`0..10` on `u8` checks only `< 10`), N7 drops a
  `!{c}` that a sibling interval already excludes, and N8 turns a `!{c}` at an interval end into an exclusive end, so
  `0.. & !{0}` compiles to the single comparison `> 0`.
- A domain that admits every value or none at every pointer width is an error
  (`domain admits every u8 value; remove the domain`, `domain admits no u8 value`); `..` inside a larger expression is
  fine. It is decided from the exact form of each width (the residue-class form of `Within`, ADR 0026), so `{1} | !{1}`
  and `mul(2) & !mul(2)` are caught, and from the normalized tree where a width has no form.
- Packed's `with = non_zero` (ADR 0029) is ANDed into the resolved tree as `!= 0` and normalized again, so N8 sees the
  same input.
- `ilog2` is typed away. `ilog2 in S` holds the values with `ilog2` in `S`, the binary-digit classes `2^k..2^(k + 1)`;
  typing folds every `ilog2` atom into ranges of the value at each pointer width (`ilog2_preimage`): each result `k` the
  atom accepts becomes `2^k..2^(k + 1)`, and adjacent results merge. No resolved node carries the lens, the emitted
  check is a range compare, and the domain has an exact interval form, so closure and `Within` proofs, `MIN`/`MAX` and
  clamping treat it as any union of intervals.
- Zero has no `ilog2`. An `ilog2` atom holds for zero exactly when it is a complement (`!= k`, not a multiple), and a
  complemented range is a `Not` node, so zero lies in no `ilog2 in S` and in every complement of one: `ilog2 !in S` and
  `!` inside `S` always complement `in`, whatever shape the parser gives them (`fold_atom`).
- The domain is checked before `valid` callbacks, which run in declaration order (`ValidationCfg::emit`): callbacks only
  ever see in-domain values, and the cheap rejection runs first.

### Zero membership

- Zero membership is decided once the domain is resolved, exactly at every width (`ResolvedDomain::excludes_in`,
  `contains`). Nothing asks earlier: `ValidationCfg::domain_excludes_zero` asserts that the domain is resolved, and
  bitflag's "must include zero" check runs after resolution.
- `NonZero` storage (ADR 0012) is inferred only from that answer, so validated construction never reaches the zero test
  of `NonZeroX::new` (or the debug-build zero test before `new_unchecked`). The answer and the emitter read the same
  resolved tree.

### Other domains

- A float subject uses the same grammar and parser with float constants; its NaN rules, divisors and functions are ADR
  0004's.
- `refine` (ADR 0006) uses the same grammar, parser and resolution.
- Text domains use braces too (`{"a", "b"}`) but keep their own parser (`zz_lib::set`, ADR 0030). They never go through
  the integral parser.

## Evidence

Measured instruction counts of alternatives to the emitted shape (the generated check against a hand-written one):

+-----------------------------------------------------------+------------------------+
| Alternative                                               | Instructions           |
+===========================================================+========================+
| `let`-binding a lens result instead of repeating the call | 23 vs 21 (armv7, `Os`) |
+-----------------------------------------------------------+------------------------+
| Canonicalizing `!=` into two intervals                    | 16 vs 8                |
+-----------------------------------------------------------+------------------------+
| De Morgan, distribution, expanding float negations        | 8 vs 4                 |
+-----------------------------------------------------------+------------------------+

## Rejected alternatives

- **Comma-separated ranges.** Commas are reserved for ANDed lists.
- **`in = 1..=1023 + 49_152..=65_535`, `+` as the union.** Replaced by a single range or a bracket list.
- **A single range or a bracket list `[a.., b..]`.** Replaced by the logical expression below, a user-approved breaking
  change; no further reason recorded. Its rules stay: constant bounds only (user: "`u32::MAX` is ok, `MAX` is not …
  `foo..` is also not ok as foo is a var"), ranges sorted and merged, sign-and-magnitude bounds.
- **A logical expression `(1..12 || 87..) && !=10 && !%3`.** Called "made up" by the user: comparisons had no left side
  (`!=10`); `%3` reads backwards (in Rust, `x % 3` nonzero means *not* divisible), so `!%3` double-negates; `||` between
  sets matches neither Rust nor math. The tree already had set semantics, so commit `13703fb` changed only the parser;
  resolution, the zero probe and the proofs did not change.
- **Interval brackets `[1, 12)`, `∪`, `∈`.** rustc does not lex them ("unexpected closing delimiter", "unknown start of
  token"). Rust ranges are the interval notation that is available.
- **Set-builder notation.** Too verbose (user).
- **Rust with an explicit hole (`_ % 3 != 0 && _ != 10`).** The longest option, and ranges would still need an invented
  `_ in 1..12`.
- **`3Z` / `16Z + 3`.** Rust readers know suffixes as types (`3u8`). User: "3Z is a no go, use mul(3)". Residues are
  written `rem_euclid(16) in {3}`.
- **A difference operator `-` / constant arithmetic.** "`1..10 - 2` should in no case be `1..8`" (user). `& !` is
  preferred.
- **User constants in bounds.** Constants are evaluated at expansion time for zero membership and the closure proofs.
  Allowing user constants would give up those analyses for any atom that used one.
- **No precedence at all.** Tried: mixing `|` and `&` required parentheses, on the argument that ∪/∩ have no agreed
  precedence. Reverted by the user ("AndOverOr was exception, let's bring that one back"). Kept from the attempt: the
  renderer still parenthesizes, and the NaN hint reads `(domain) & !is_nan`.
- **A leading `!abs in S`.** It reads as complementing `abs`; `abs !in S` reads as "not in", as in Kotlin. `abs in !S`
  stays because `!` inside value sets is needed anyway.
- **`in` sets running to the end of the expression.** Implemented first and replaced: it needed parentheses even where
  the reading was unambiguous.
- **`let`-binding lens results.** +2 instructions (Evidence); the call is repeated instead, and LLVM CSEs it.
- **`ilog2` instead of `is_power_of_two`.** No set of `ilog2` results is exactly the powers of two, so `ilog2` stands
  beside it, for "values of this magnitude"; `is_power_of_two` and `count_ones in {1}` stay.
- **A runtime `ilog2` call in the emitted check.** It panics on zero, needs `checked_ilog2` and a fallback, and costs
  more than the range compare that decides the same.
- **Zero in no `ilog2` image, complements included.** It would make `ilog2 !in S` differ from `!(ilog2 in S)`, which
  every other lens keeps equal.
- **Canonicalizing `!=` into intervals.** Doubles the instructions (Evidence). Exclusions stay single comparisons.
- **De Morgan, distribution, expanding float negations.** Doubles the instructions (Evidence), and is wrong for floats
  without `is_nan`.
- **Arbitrary paths, closures and calls.** "Purity and totality are unverifiable; `valid = path` already exists."
- **`powi` and transcendentals.** Membership would depend on the opt-level or the platform.
- **`pow` as a lens.** It can overflow.
- **Parenthesized constants (accepted with lookahead).** Ambiguous with grouping, and with no arithmetic nothing needs
  them.
- **Accepting tautologies and contradictions silently.** Rejected; no further reason recorded. `domain = ..` is an
  error, while `..` inside a larger expression is fine.
- **Folding out-of-range constants on fixed-width types.** `1..=300` on `u8` silently meant `1..`; the user chose an
  error at the constant, and folding only where a constant fits some pointer widths and not others.
- **An untyped zero probe before the value type is known.** It evaluated the tree at zero in three-valued logic, ignored
  a lens beside `mul` (it read `abs_diff(5) in !mul(3)` as excluding zero, which a bitflag then rejected), and no
  storage decision needs zero membership before resolution.
- **Keeping `[..]` beside the expression syntax, or migration diagnostics.** AGENTS.md forbids compatibility shims and
  migration diagnostics, and the user declined them.

## Consequences

- Some meanings are longer to write: `abs in ..=1000` for `abs <= 1000`, `c.. & !{c}` for `>c`. N8 keeps them free at
  runtime.
- A named constant cannot be used in a domain; the value has to be repeated as a literal.
- The ambiguity errors quote the user's spelling and name both readings (`t_domain.rs`).
- `domain = ilog2 in 3..=5` on `u16` is `8..=63` and publishes `MIN = 8`, `MAX = 63`.
- Every analysis (zero membership, closure proofs, `Within` forms, `refine`'s subset check, storage hulls) reads the
  same resolved tree, so a domain means the same thing to each of them.
