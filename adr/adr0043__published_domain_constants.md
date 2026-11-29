# ADR 0043: The domain published as constants (`MIN`, `MAX`, `DOMAIN`)

- Status: Implemented
- Date: 2026-11-29
- Related: `PLAN_2.md` G3 ("Publish the domain as items");
  `src/integral_items.rs` (`make_domain_consts`, `make_first`, `Extreme`),
  `src/float.rs` (`float_bounds`), `src/zz_domain_float.rs`
  (`ResolvedFloatDomain::extremes`), `src/zz_domain_within.rs`
  (`ValidationCfg::lowest`, `highest`), `src/integral_cfg.rs`
  (`IntegralFlag::DomainConsts`, `IntegralName::MinConst`, `MaxConst`,
  `DomainConst`), `src/bitflag.rs` (`check_domain_consts`); ADR 0004, ADR 0006,
  ADR 0009, ADR 0013, ADR 0024, ADR 0035, ADR 0041

## Context

A consumer writing its own message ("retries must be in 1..=10") or a default
restates the range the domain already holds, and keeps a const assertion to
catch the two drifting apart. Typekin knows both the domain as written and, for
most domains, its smallest and largest member at expansion: `FIRST` already
publishes the lowest valid value of a counter from the validation's `Within`
form (ADR 0024), per pointer width (ADR 0013), built without validation.

## Decision

- **Three associated constants** on every integral wrapper (every entry point:
  `integral`, the fixed-profile ones, `nominal` and the circular profiles
  included) and every float wrapper with a domain (`domain`, or
  `with = non_zero` alone, whose domain is `!{0}`):
  - `pub const DOMAIN: &'static str`: `ValidationCfg::domain_text()`, the domain
    as written (with ADR 0041's `refine`, the accepted domain's text, since that
    accessor follows it). The integral and float domain grammar has no quotes,
    so the text obeys `PLAN_2.md` G3's no-quote rule.
  - `pub const MIN: Self` and `pub const MAX: Self`: the smallest and the
    largest valid value, built through the storage path without validation, as
    `FIRST` is. They are members by construction, so `try_make(MIN.raw())` is
    `Ok`. Plain associated constants: no `konst_*` flag decides them.
  - Visibility is `pub`, capped by the type's own, as `FIRST` and the other
    generated constants. Names come from the names table.
- **Integers** read `MIN` and `MAX` from the validation's `Within` form at each
  pointer width (`ValidationCfg::lowest` and `highest`: a form's pieces end in
  members), grouped per width like `FIRST` (`by_width_grouped`); a width whose
  domain is empty has neither. The raw type's own extremes are spelled
  `{raw}::MIN`/`{raw}::MAX`, other values as literals. `FIRST` now shares this
  emitter (`per_width_const`, `Extreme`), so `FIRST` and `MIN` are equal.
- **Floats**: the smallest and the largest member that is a number
  (`ResolvedFloatDomain::extremes`). Between consecutive breakpoints (interval
  ends, `!=` values, both zeros, `MIN_POSITIVE`, `MAX`, and the infinities, each
  with both signs) every test on the value itself is constant, so each extreme
  is a breakpoint or its neighbour (`next_up`/`next_down` in the subject type),
  and exact evaluation of those candidates finds it:
  - an exclusive bound gives the next representable value (`0.0..1.0` has
    `MAX == 1.0_f64.next_down()`, `-1.0..1.0` on `f32` steps in `f32`);
  - an unbounded end gives the infinity, which is a member (`0.0..` has
    `MAX == f64::INFINITY`); a domain admitting NaN still has numeric extremes
    (`!{0.5}`: the two infinities);
  - where both zeros are members and an extreme is zero, it is `+0.0` (the zeros
    compare equal; `+0.0` is the zero `Default` builds); `-0.0` only where it
    alone is valid;
  - emitted as `::core::primitive::fNN::INFINITY`/`MAX` (negated for the other
    end) or an exact unsuffixed literal of the subject type. The membership
    evaluation now classifies an `f32` subject in `f32`: an `f32` subnormal
    widened to `f64` is normal there, so `is_normal & 0.0..` on `f32` would
    otherwise publish a subnormal `MIN` outside the domain.
- **Where they cannot be found**, the flag is an error, as `FIRST`'s is: `valid`
  callbacks (opaque at expansion; floats included, whose extremes are the
  domain's alone), an integer domain without a form (`count_ones in {3}`, a
  modulus or piece count above the form limits), a float domain with a function
  lens (`abs in ..=1.0`) or `mul` (truth not constant between breakpoints), and
  a float domain admitting only NaN (`is_nan`: no number to publish). The error
  names the reason ("`valid = is_odd` is opaque", "the domain uses
  `count_ones`") and asks for `without = domain_consts`; it is reported at the
  first callback, else at the domain, or at an explicit `with = domain_consts`.
- **The flag `domain_consts`** (on by default) covers all three:
  `without = domain_consts` removes them. It never publishes a part: a type
  either has all three or none. An explicit `with = domain_consts` on a type
  without a domain is an error.
- **Bitflag value types** publish them only on request
  (`integral = [with = domain_consts]`), as they take enum storage: their
  variants' constants live in the same impl (`ThingyValue::Read`), so a variant
  named `MIN`, `MAX`, or `DOMAIN` would collide, and the numeric order of a flag
  set is rarely what a consumer asks for. With the flag, such a variant is an
  error at the variant. `packed` records never get them: their validation is a
  generated callback and they keep only the integral core flags.
- **No collision with primitive constants.** Typekin publishes no `MIN`/`MAX`
  with the primitive's meaning: `core_float` forwards only `RADIX`,
  `MANTISSA_DIGITS`, `DIGITS`, and the exponent bounds, and `core_int` only
  `BITS`. On a wrapper `MIN`/`MAX` mean the domain's extremes; the primitive's
  remain `f64::MAX`, `u8::MAX`.
- Visible value fields and generic wrappers get them too: the constants are
  values the domain admits, and construction adds the marker fields.

## Rejected alternatives

- **`DOMAIN` alone beside callbacks, `MIN`/`MAX` left out** (the first
  implementation, 2026-11-29, chosen so that existing types with a domain and
  callbacks kept compiling). The crate has no users to keep compiling, and the
  omission was a silent, configuration-dependent API: adding a callback removed
  two constants, and the failure surfaced at a distant use as a missing item
  instead of at the attribute (AGENTS.md: no silent downgrades). `DOMAIN` alone
  also misstates the validation where callbacks reject more.
- **Searching for float extremes of lens or `mul` domains.** Their truth changes
  between breakpoints; a search over all values is too slow, and a guess could
  publish a non-member.
- **Publishing on bitflag value types by default.** Collides with variant
  constants of those names and adds numeric extremes to sets of flags.
- **`-0.0` as the `MIN` of `0.0..=1.0`** (strict total order). Surprising when
  printed and different from `Default`; the zeros compare equal.

## Consequences

- Every integral and float type with a domain gains three public items; a user
  `impl` declaring `MIN`, `MAX`, or `DOMAIN` on such a type now conflicts and
  needs `without = domain_consts`, and so does every type with a domain and
  `valid` callbacks or a domain typekin cannot bound.
- Every checked-in expansion of a type with a domain is stale until regenerated.
- `FIRST` of a domain whose lowest value is the raw type's maximum is now
  spelled `{raw}::MAX` instead of a literal; the value is unchanged.
