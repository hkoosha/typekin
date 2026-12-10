# ADR 0069: The `ilog2` lens

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/domain/int.rs` (`LensKind::Ilog2`, `ilog2_preimage`, `ilog2_admits_zero`, `check_sign`),
  `typekin-macros/src/zmachinery/zz_forward.rs` (the `ilog2` row), `typekin-macros/src/domain/syntax.rs` (module doc);
  ADR 0003, ADR 0041

## Context

The domain language has `is_power_of_two` and `count_ones in {1}` for powers of two, but no way to say "values of this
magnitude", the binary-digit classes `2^k..2^(k + 1)`. The owner asked whether a `log2` could replace `is_power_of_two`;
it cannot (no set of `ilog2` results is exactly the powers of two), but it is worth having beside it.

## Decision

- `ilog2 in S` and `ilog2 !in S` are lens images over unsigned integers (signed is an error, as for `isqrt`). The lens
  result is `u32`.
- Typing folds every `ilog2` atom into ranges of the value at each pointer width (`ilog2_preimage`): each result `k` the
  atom accepts becomes `2^k..2^(k + 1)`, adjacent results merge, and no resolved node carries the lens. The emitted
  check is a range compare, never a call of `ilog2`, and the domain has an exact interval form, so closure and `Within`
  proofs, `MIN`/`MAX`, and clamping treat it as any interval union.
- Zero has no `ilog2`. An atom holds for zero exactly when it is a complement (`!= k`, not a multiple), and a
  complemented range is a `Not` node, so zero lies in no `ilog2 in S` and in every complement of one: `ilog2 !in S` and
  `!` inside `S` always complement `in`, whatever shape the parser gives them. The untyped zero probe answers the same.

## Consequences

- `domain = ilog2 in 3..=5` on `u16` is `8..=63` and publishes `MIN = 8`, `MAX = 63`.
- `count_ones` and `count_zeros` stay (decided separately); `is_power_of_two` stays as the proof-friendly spelling of
  powers of two.

## Rejected alternatives

- **A runtime `ilog2` call in the emitted check.** It panics on zero, needs `checked_ilog2` and a fallback, and costs
  more than the range compare that decides the same.
- **Zero in no `ilog2` image, complements included.** It would make `ilog2 !in S` differ from `!(ilog2 in S)`, which
  every other lens keeps equal.
