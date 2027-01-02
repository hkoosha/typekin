---
type: domain
title: "Numeric domains"
description: "Integer sets, float membership and published extremes."
sources:
  - resource: "typekin domain syntax and resolution, pointer widths, validation, ADRs 0002–0004 and 0023"
---
# Numeric domains

## Integer set language

- The integral `domain` is a set expression (`(1..12 | 87..) & !{10} & !mul(3)`) with no comparisons and no arithmetic;
  its EBNF grammar, the source of truth, is the module doc of `domain/syntax.rs`. The consumer's own functions narrow it
  by a top-level `&` (`1.. & self::is_prime(_)`): `domain::syntax::Condition` splits them from the set, and the rest of
  the code calls them callbacks. Their path needs a `::`; reject them in a union, a complement, parentheses, or after
  `in`. `Self` in a path is the annotated type (`call_callback`), wherever the call stands. Typekin parses the set untyped, resolves it
  where the value type is known (`numeric::maker::ekran`, `ekran_with`, `bitflag::Maker::ekran`) and normalizes
  without adding comparisons. Merge ranges only on the same operand and absorb excluded endpoints where possible.
  Reject a domain proven empty or universal across all supported widths.
  NonZero storage is inferred only from exact zero membership of the resolved domain, so validated construction never
  reaches the zero test of `NonZeroX::new` (or the debug-build zero test before `new_unchecked`); keep that membership
  and the emitter on the same resolved tree. The `ilog2` lens folds into ranges of the value at typing (ADR 0002), so no
  resolved node carries it. Reject a `!` directly after `in` (`abs in !..3`) and name the `!in` form; inside parentheses
  it is fine. Zero has no `ilog2`, so a set after `ilog2 in` never admits it, with a `!` inside too (`without_zero`).
- Type each constraint against its operand: signed `abs` has an unsigned result even at `MIN`. Keep domain tests
  pure and defined for every input. Integer divisors must be at least two. A set bound must fit at least one
  supported width, but a function argument must fit every supported width.
- For `usize` and `isize`, resolve bounds (including primitive limits) for all of `Width::ALL` (16, 32 and 64 bits,
  ADR 0003). Fold out-of-range bounds mathematically, never truncate them. Share fixed-width analysis unless another
  operand depends on pointer width. Use `by_width`, `by_width_grouped` or `pointer_width_cfg` to share equal results
  and select differences by `cfg(target_pointer_width)` in the consuming crate, not on the macro host.

## Published and accepted values

- A type has one `domain`. Validation, failure messages, closure proofs and `check_free`, storage, `FIRST`,
  `next`, the domain's extremes and the lossless conversions (`Maker::held`) all read it through `ValidationCfg`'s
  accessors. Its functions run after the set, in the order written, and are opaque to proofs and storage.
- What a type publishes for other types can be wider than what it accepts: a visible field publishes every raw value,
  and a packed record a conservative hull. Use [published facts](within.md) as a source bound, never as a target's
  acceptance test.

## Float membership and totality

- Float domains use float constants (`fNN::MAX`, `fNN::consts::PI`, emitted through `::core`). Ranges, rosters, and
  multiples reject NaN; complement is taken within the type, so `!{0.5}` admits NaN. For `ieee_float` and float `point`,
  `Eq`, `Ord`, and `Hash` require a domain that rejects NaN (decided at parse time) and admits at most one zero
  (`Cfg::settle_float_zeros`, on the resolved domain), and a private value field; explicitly requesting them
  otherwise is an error. `Hash` hashes `to_bits()`. With a private value field, a `core_float` query (`is_nan`,
  `is_normal`, …) returns a constant when every sign-and-`FpCategory` class the domain may admit gives the same
  answer; keep that analysis a sound over-approximation and keep the sampled soundness tests.
- `normalized_float` intersects its domain with `!is_nan` before resolution (`Domain::without_nan`; `!is_nan` alone
  without a domain) and writes every value as `raw + 0.0` (`StoragePlan::positive_zero`, on the one write path), so
  it never holds `-0.0` and primitive equality is bitwise equality. It publishes `neg_zero: false`, and `pos_zero`
  where its domain admits either zero (`Maker::stored_flags`); as a target it still accepts `-0.0`. Its domain must admit both zeros or neither, an
  error otherwise: validation may then test the raw value, and closure, `Within`, and clamping proofs over the
  resolved domain hold after normalization. `Eq`, `Ord`, and `Hash` default on and need a private value field.
- Reject literals that overflow to infinity or underflow from nonzero to zero. Float divisors must be finite,
  positive and exactly representable in the operand type (`0.125` qualifies, `0.1` does not). Test NaN with `is_nan`,
  not equality against a constant. Reversing a comparison is not the complement of the float range.
- `total_float` changes comparisons, not domain membership or published extremes. Order by the raw primitive's
  `total_cmp` and use `to_bits()` for equality and hashing, including both signed zeros and every NaN bit pattern.
  Totality requires neither validation nor privacy. `without = ord` leaves `partial_cmp` returning `Some`.
- On a primitive-equality NaN-free `Ord` type, compare with `<` and `>` and treat the remaining case as equal. Leave `min`, `max`
  and `clamp` to `Ord` there. If a float selection can return NaN, closure requires that both signs pass and that
  there be no opaque callbacks. Integer closure proofs do not account for rounding.

## Published extremes

- The domain's extremes (ADR 0023; no flag): `DOMAIN.min()` and `DOMAIN.max()` of the published domain, the smallest and
  largest valid value, on every integer- and float-backed type (`nominal` and bitflag value types included) where they are
  found; there are no inherent `MIN`, `MAX`, or `DOMAIN` constants and no facet `Bounded` trait. They are built without
  validation like `FIRST` (integers from the `Within` form per pointer width, the raw type's extremes without a domain;
  floats from `ResolvedFloatDomain::extremes`: the next representable value at an exclusive bound, infinities at open
  ends and without a domain, `+0.0` over `-0.0`, never NaN), as one `facet::base::DomainConsts` that `with_extremes` is
  written from. Where they cannot be found (callbacks, no form, a float lens or `mul`, NaN only) both are `None`,
  and nothing is an error: a consumer unwraps in a constant (`const { Port::DOMAIN.min().unwrap() }`) and fails there.
- `DOMAIN.domain_dsl()` (`ValidationCfg::domain_dsl()`, builder `with_domain_dsl`) is the domain in the domain
  language, the set and then the callbacks, whether or not the extremes are known. It must parse again as a
  `domain`: `_` without validation. Packed publishes its fields (`#[bits(0..8)] id: PageId`, `fields_dsl`) and text its
  restricting arguments (`len = 1..=8, domain = ..`, `Cfg::domain_dsl()`). `None` is left to handwritten types. Paths are the caller's spelling (`hide::as_written`), not the re-anchored one.
- For float extremes, test breakpoints and their adjacent representable values only where membership is constant
  between consecutive breakpoints. Include range endpoints, exclusions and sign and category boundaries. Step and
  classify in the subject's precision: `0.0..1.0` on `f32` ends at `1.0_f32.next_down()`, and an `f32` subnormal
  becomes a normal `f64` on widening.

Apply these distinctions to [closure proofs](closure.md), [domain publication](within.md), [storage](storage.md) and [conversions](numeric-api.md).
