# ADR 0023: The domain published as constants (`MIN`, `MAX`, `DOMAIN`)

- Status: Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-10)
- Related: `typekin-macros/src/integral/items.rs` (`domain_consts`, `extremes`), `typekin-macros/src/integral/float.rs`
  (`float_bounds`), `typekin-macros/src/domain/float.rs` (`ResolvedFloatDomain::extremes`),
  `typekin-macros/src/zmachinery/rt/base.rs` (`DomainConsts`), `typekin-macros/src/duration.rs` (`domain_consts`),
  `typekin-macros/src/bitflag.rs` (`check_domain_consts`), `typekin-macros/src/ztests/e2e/test_domain_consts.rs`; ADR
  0001, ADR 0002, ADR 0003, ADR 0004, ADR 0006, ADR 0007, ADR 0010, ADR 0012, ADR 0014, ADR 0022, ADR 0026, ADR 0027,
  ADR 0028, ADR 0029, ADR 0035, ADR 0038

## Context

A consumer writing its own message ("retries must be in 1..=10") or a default restates the range the domain already
holds, and keeps a const assertion to catch the two drifting apart. A consumer clamping a duration count by hand
(`try_from_count(n.clamp(1, 300_000)).unwrap()`) restates it too. Typekin knows both the domain as written and, for most
domains, its smallest and largest member at expansion: `FIRST` (ADR 0014) already publishes the lowest valid value of a
counter from the validation's `Within` form (ADR 0026), per pointer width (ADR 0003), built without validation.

## Decision

### Three constants, all or none

- **Every integral wrapper** (every entry point: `integral`, the fixed-profile ones, and the circular profiles),
  **every float wrapper**, and **every duration** with a domain publishes three associated constants; `nominal` (and
  `version`, a `nominal`) only with `with = domain_consts`, since its preset reads no value as a quantity:
  - `pub const DOMAIN: &'static str`: `ValidationCfg::domain_text()`, the domain as written; with `refine` the accepted
    domain's text, since that accessor follows it (ADR 0006), and with `with = non_zero` folded in (`!{0}` alone for a
    float with `non_zero` and no `domain`). The integral, float, and duration domain grammar has no quotes, so the text
    obeys ADR 0007's rule that typekin's words contain no quote or backtick.
  - `pub const MIN: Self` and `pub const MAX: Self`: the smallest and the largest valid value, built through the storage
    path without validation (ADR 0012), as `FIRST` is. They are members by construction, so `try_make(MIN.raw())` is
    `Ok`. Plain associated constants: no constness level decides them (ADR 0010).
  - Visibility is `pub`, capped by the type's own, as for `FIRST` and the other generated constants. Names come from the
    family's names table (ADR 0001).
- **The flag `domain_consts`** (on by default) covers all three: `without = domain_consts` removes them. It never
  publishes a part: a type has all three or none. Without a domain the default flag publishes nothing, and an explicit
  `with = domain_consts` is an error at the flag
  (`` `domain_consts` publishes the domain, but there is none; add a `domain` or remove `with = domain_consts` ``).
- **One owner.** `rt::base::DomainConsts` holds the domain text and the least and greatest value per group of pointer
  widths; integral, float, and duration build it once. `DomainConsts::inherent` writes the inherent constants, and the
  runtime's `Bounded` impl under `with = rt` is written from the same tokens (ADR 0038).

### Integers

- `MIN` and `MAX` are the least and the greatest member of the validation's `Within` form at each pointer width
  (`ValidationCfg::hull`: a form's pieces end in members), grouped per width (`by_width_grouped`); a width whose domain
  is empty has neither. The raw type's own extremes are spelled `{raw}::MIN`/`{raw}::MAX` (`Extreme`), other values as
  literals. A lens the domain language folds into ranges is an interval union like any other (ADR 0002):
  `domain = ilog2 in 3..=5` on `u16` is `8..=63` and publishes `MIN = 8`, `MAX = 63`.
- `FIRST` reads the same `extremes`, so `FIRST` and `MIN` are equal, and a `FIRST` that is the raw type's maximum is
  spelled `{raw}::MAX`.

### Floats

- `MIN` and `MAX` are the smallest and the largest member that is a number (`ResolvedFloatDomain::extremes`). Between
  consecutive breakpoints (interval ends, `!=` values, both zeros, `MIN_POSITIVE`, `MAX`, and the infinities, each with
  both signs) every test on the value itself is constant, so each extreme is a breakpoint or its neighbour
  (`next_up`/`next_down` in the subject type), and exact evaluation of those candidates finds it:
  - an exclusive bound gives the next representable value (`0.0..1.0` has `MAX == 1.0_f64.next_down()`; `-1.0..1.0` on
    `f32` steps in `f32`);
  - an unbounded end gives the infinity, which is a member (`0.0..` has `MAX == f64::INFINITY`); a domain admitting NaN
    still has numeric extremes (`!{0.5}`: the two infinities);
  - where both zeros are members and an extreme is zero, it is `+0.0` (the zeros compare equal; `+0.0` is the zero
    `Default` builds); `-0.0` only where it alone is valid.
- Emitted as `::core::primitive::fNN::INFINITY`/`MAX` (negated for the other end) or an exact unsuffixed literal of the
  subject type (`float_value`).
- The membership evaluation classifies an `f32` subject in `f32`: an `f32` subnormal widened to `f64` is normal there,
  so `is_normal & 0.0..` on `f32` would otherwise publish a subnormal `MIN` outside the domain (ADR 0004 owns the float
  queries).

### Durations

- `MIN` and `MAX` are `Self` of the duration of the least and the greatest count of the resolved `u64` domain's `Within`
  form (`ValidationCfg::hull`, the same machinery as integral's), built without validation; `DOMAIN` is the domain text
  the failure messages use, in counts (ADR 0035). A count is width-independent, so in practice there is one group of
  pointer widths; the per-width grouping is kept because it is the shared emitter's.
- **The implicit bound is no domain.** Without a `domain`, `mins` and `hours` validate `..=max_count` (ADR 0035), which
  the user did not write. It publishes nothing (`Cfg::unwritten`), so `DOMAIN` is always text the user wrote and
  `MIN`/`MAX` mean "the domain's ends", never a `Duration` limit.
- A duration is a struct; no variant can take these names, so there is no collision check.

### Where they cannot be found

- The flag is then an error, as `counter` is where it needs `FIRST` (ADR 0014): `valid` callbacks (opaque at expansion;
  on floats too, whose extremes are the domain's alone; `refine`'s callbacks included), an integer or duration domain
  without a form (`count_ones in {3}`, a modulus or piece count above the form limits of ADR 0026), a float domain with
  a function lens (`abs in ..=1.0`) or `mul` (truth not constant between breakpoints), and a float domain admitting only
  NaN (`is_nan`: no number to publish). Durations have no callbacks, so only a domain without a form refuses.

- The error names the cause and the remedy (`DomainConsts::refusal`):

  ``` text
  `MIN` and `MAX` need the smallest and the largest valid value at expansion time, but `valid = is_odd` is opaque; add `without = domain_consts`
  ```

  It is reported at an explicit `with = domain_consts` (which it asks to replace by `without = domain_consts`), else at
  the first callback, else at the domain.

### Bitflag value types and packed records

- Bitflag value types (ADR 0028) publish them only on request (`integral = [with = domain_consts]`): their variants'
  constants live in the same impl (`ThingyValue::Read`), so a variant named `MIN`, `MAX`, or `DOMAIN` would collide, and
  the numeric order of a flag set is rarely what a consumer asks for. With the flag, such a variant is an error at the
  variant (`check_domain_consts`).
- Packed records (ADR 0029) never get them: their validation is a generated callback and they keep only the integral
  core flags.

### No collision with primitive constants

Typekin publishes no `MIN`/`MAX` with the primitive's meaning: the `core_float` group forwards only `RADIX`,
`MANTISSA_DIGITS`, `DIGITS`, and the exponent bounds, and `core_int` only `BITS` (ADR 0022). On a wrapper `MIN`/`MAX`
mean the domain's extremes; the primitive's remain `f64::MAX`, `u8::MAX`.

Visible value fields and generic wrappers get them too: the constants are values the domain admits, and construction
adds the marker fields.

## Rejected alternatives

- **`DOMAIN` alone beside callbacks, `MIN`/`MAX` left out.** Implemented first (`2a0bf01`) so that existing types with a
  domain and callbacks kept compiling, and removed (`0673f12`). The crate has no users to keep compiling, and the
  omission was a silent, configuration-dependent API: adding a callback removed two constants, and the failure surfaced
  at a distant use as a missing item instead of at the attribute (no silent downgrades). `DOMAIN` alone also misstates
  the validation where callbacks reject more.
- **Searching for float extremes of lens or `mul` domains.** Their truth changes between breakpoints; a search over all
  values is too slow, and a guess could publish a non-member.
- **Publishing on bitflag value types by default.** Collides with variant constants of those names and adds numeric
  extremes to sets of flags.
- **`-0.0` as the `MIN` of `0.0..=1.0`** (strict total order). Surprising when printed and different from `Default`; the
  zeros compare equal.
- **Publishing the implicit `mins`/`hours` bound** as a duration's domain. It would make `DOMAIN` a string the user
  never wrote and `MAX` a `Duration` limit rather than a domain end; `from_count_clamped` (ADR 0027) already covers
  clamping to it.
- **Leaving duration without them** (its first design listed `MIN`, `MAX`, `DOMAIN` as "not generated"). A consumer
  abstracting `raw`, `try_make`, `MIN`, and `MAX` over several wrappers, durations among them, had to restate the domain
  by hand.

## Consequences

- Every integral, float, and duration type with a domain has three public items; a user `impl` declaring `MIN`, `MAX`,
  or `DOMAIN` on such a type conflicts and needs `without = domain_consts`, and so does every type with a domain and
  `valid` callbacks or a domain typekin cannot bound.
- `Timeout::MIN`, `Timeout::MAX`, and `Timeout::DOMAIN` exist for
  `#[typekin::duration(unit = millis, domain = 1..=300_000)]`.
- Generic code reaches them through the runtime's `Bounded` under `with = rt` (ADR 0038); without `rt` they are inherent
  only.
