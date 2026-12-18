# ADR 0023: The domain's extremes and text (`DOMAIN.min()`, `.max()`, `.text()`)

- Status: Accepted (implemented as inherent `MIN`, `MAX`, `DOMAIN`); the 2026-12-17 revision (extremes in the domain,
  `Bounded` removed): Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-12; 2026-12-17: `MIN`, `MAX`, `DOMAIN` move into the published domain, `Bounded` and
  the `domain_consts` flag removed)
- Related: `typekin-macros/src/integral/items.rs` (`extremes`), `typekin-macros/src/integral/float.rs` (`float_bounds`),
  `typekin-macros/src/domain/float.rs` (`ResolvedFloatDomain::extremes`), `typekin-macros/src/zmachinery/facet/base.rs`
  (`DomainConsts`), `typekin-macros/src/bitflag.rs` (`check_domain_consts`),
  `typekin-macros/src/ztests/e2e/test_domain_consts.rs`; ADR 0001, ADR 0002, ADR 0003, ADR 0004, ADR 0006, ADR 0007, ADR
  0010, ADR 0011, ADR 0012, ADR 0014, ADR 0022, ADR 0026, ADR 0027, ADR 0028, ADR 0029, ADR 0038, ADR 0041

## Context

A consumer writing its own message ("retries must be in 1..=10") or a default restates the range the domain already
holds, and keeps a const assertion to catch the two drifting apart. Typekin knows both the domain as written and, for
most domains, its smallest and largest member at expansion: `FIRST` (ADR 0014) already publishes the lowest valid value
of a counter from the validation's `Within` form (ADR 0026), per pointer width (ADR 0003), built without validation.

Until 2026-12-17 these facts were three inherent constants (`MIN`, `MAX`, `DOMAIN`) plus the facet crate's `Bounded` trait
for generic code. Every type now publishes one domain value through its kind's trait in `typekin-proof` (`IntKin`,
`FloatKin`; ADR 0026), in every expansion mode (ADR 0041); the extremes are facts about that domain and live in it.

## Decision

### The extremes and the text are accessors of the published domain

```rust
use typekin::prelude::*;

#[typekin::integral(domain = 1..=1023)]
pub struct Port(u16);

const LOW: Port = Port::DOMAIN.min().unwrap();      // Port at 1
const HIGH: Port = Port::DOMAIN.max().unwrap();     // Port at 1023
const TEXT: &str = Port::DOMAIN.text().unwrap();    // "1..=1023"
```

- The domain (`IntDomain<Self>`, `FloatDomain<Self>`; ADR 0026) carries them through its builder
  `with_extremes(min: T, max: T, text: &'static str)`, read with the `const fn` accessors `min()`, `max()` and `text()`,
  each an `Option`: `None` where typekin cannot compute the extremes (below). A consumer that relies on them unwraps in
  a constant, `const { Port::DOMAIN.min().unwrap() }`, so their absence is a compile error at that use. Generic and
  generated code reads them fully qualified (`<T as ::typekin::proof::IntKin>::DOMAIN.min()`); users with
  `use typekin::prelude::*;` (the `Kin` traits are in the prelude) write `Port::DOMAIN.min()`.
- **Every type whose extremes typekin can compute** carries them, and the text beside them where a domain is written:
  every integral wrapper (every entry point: `integral`, the fixed-overlay ones, the circular overlays, and `nominal`),
  every bitflag value type, and every float wrapper, with a domain or without one:
  - `text()`: `ValidationCfg::domain_text()`, the domain as written; with `refine` the accepted domain's text, since
    that accessor follows it (ADR 0006). The integral and float domain grammar has no quotes, so the text obeys ADR
    0007's rule that typekin's words contain no quote or backtick.
  - `min()` and `max()`: the smallest and the largest valid value, built through the storage path without validation
    (ADR 0012), as `FIRST` is. They are members by construction, so `try_make(min.raw())` is `Ok`. Part of the domain's
    associated constant: no constness level decides them (ADR 0010). Without a domain every raw value is valid, so they
    are the raw type's extremes (an integer's `MIN`/`MAX`, a float's infinities). They return `T` by value and need
    `T: Copy` on those two accessors only, which every integer and float type is (ADR 0019: no flag turns it off).
  - One domain per group of pointer widths where they differ (ADR 0003), as for the form.
- **Every expansion mode** publishes them (ADR 0041): the domain needs only `typekin-proof`, never `typekin-facet`.
- **No flag.** The domain carries the extremes and text whenever typekin can compute them; it is always published, since
  proofs read it. `with = domain_consts` and `without = domain_consts` are unknown flags. `min()` and `max()` are both
  `Some` or both `None`, and `text()` is never `Some` without them: a type with a domain has all three or none, a type
  without one has the extremes or neither.
- **One owner.** `facet::base::DomainConsts` holds the domain text (where there is a domain) and the least and greatest
  value per group of pointer widths; integral and float build it once, and the `with_extremes` call is written from its
  tokens. Nothing else writes them: no inherent constant, no facet trait.

### Integers

- `min()` and `max()` are the least and the greatest member of the validation's `Within` form at each pointer width
  (`ValidationCfg::hull`: a form's pieces end in members), grouped per width (`by_width_grouped`); a width whose domain
  is empty has neither. Without a domain the form is every raw value, so `usize` and `isize` get each pointer width's
  extremes through the same path. The raw type's own extremes are spelled `{raw}::MIN`/`{raw}::MAX` (`Extreme`), other
  values as literals. A lens the domain language folds into ranges is an interval union like any other (ADR 0002):
  `domain = ilog2 in 3..=5` on `u16` is `8..=63` and publishes `min() == 8`, `max() == 63`.
- `FIRST` stays an inherent constant of counters (ADR 0014) and reads the same `extremes`, so `FIRST` and `min()` are
  equal, and a `FIRST` that is the raw type's maximum is spelled `{raw}::MAX`.

### Floats

- `min()` and `max()` are the smallest and the largest member that is a number (`ResolvedFloatDomain::extremes`; without
  a domain the two infinities, what it gives for a domain admitting every value). Between consecutive breakpoints
  (interval ends, `!=` values, both zeros, `MIN_POSITIVE`, `MAX`, and the infinities, each with both signs) every test
  on the value itself is constant, so each extreme is a breakpoint or its neighbour (`next_up`/`next_down` in the
  subject type), and exact evaluation of those candidates finds it:
  - an exclusive bound gives the next representable value (`0.0..1.0` has `max() == 1.0_f64.next_down()`; `-1.0..1.0` on
    `f32` steps in `f32`);
  - an unbounded end gives the infinity, which is a member (`0.0..` has `max() == f64::INFINITY`); a domain admitting
    NaN still has numeric extremes (`!{0.5}`: the two infinities);
  - where both zeros are members and an extreme is zero, it is `+0.0` (the zeros compare equal; `+0.0` is the zero
    `Default` builds); `-0.0` only where it alone is valid.
- Emitted as `::core::primitive::fNN::INFINITY`/`MAX` (negated for the other end) or an exact unsuffixed literal of the
  subject type (`float_value`), into `FloatDomain::with_extremes` (ADR 0004).
- The membership evaluation classifies an `f32` subject in `f32`: an `f32` subnormal widened to `f64` is normal there,
  so `is_normal & 0.0..` on `f32` would otherwise publish a subnormal `min()` outside the domain (ADR 0004 owns the
  float queries).

### Where they cannot be found

- The domain then carries none of the three: `valid` callbacks (opaque at expansion; on floats too, whose extremes are
  the domain's alone; `refine`'s callbacks included), an integer domain without a form (`count_ones in {3}`, a modulus
  or piece count above the form limits of ADR 0026), a float domain with a function lens (`abs in ..=1.0`) or `mul`
  (truth not constant between breakpoints), and a float domain admitting only NaN (`is_nan`: no number to publish). The
  domain is still published, with its form or its reason for having none. No declaration is an error for this: a
  consumer that needs the extremes unwraps them in a constant and fails there.

### Bitflag value types and packed records

- Bitflag value types (ADR 0028) carry extremes as every integral type does; their domain is published either way.
  Variants named `MIN`, `MAX`, or `DOMAIN` no longer collide (the accessors are on the domain, not the value type), so
  `check_domain_consts` keeps only names still on the value type (`BITS` with an inline `core_bits`).
- Packed records (ADR 0029) publish their claimed-bits hull through their integral core's `IntKin`; whether it carries
  extremes follows the same rule (their validation is a generated callback where it is not a form).

### No collision with primitive or user constants

Typekin forwards none of the primitive's constants but `BITS`, with `core_bits` (ADR 0022), and now writes no inherent
`MIN`, `MAX`, or `DOMAIN`: a user may declare items of those names on the type, and the primitive's own remain
`f64::MAX`, `u8::MAX`. The domain's extremes equal the primitive's (`u8::MAX`, `f64::INFINITY`) only where the domain
admits every raw value.

Visible value fields and generic wrappers get them too: the extremes are values the domain admits, and construction adds
the marker fields.

## Rejected alternatives

- **Inherent `MIN`/`MAX`/`DOMAIN` and the facet crate's `Bounded` trait** (implemented 2026-11-29 to 2026-12-17;
  superseded). Three names on every type, colliding with user items and bitflag variants; generic code reached them only
  through `Bounded` under the facet crate and only on types with a domain. The published domain already carries the facts in
  every mode and is bound to the type by its trait (ADR 0026), so the extremes became its accessors.
- **Keeping inherent `MIN`/`MAX`/`DOMAIN` where found, beside the domain's `Option` accessors.** The same fact published
  twice, under two names that can drift in documentation and review; `const { T::DOMAIN.min().unwrap() }` already turns
  absence into a compile error where a consumer relies on the value.
- **Keeping `domain_consts` to control whether the domain carries extremes** (the first draft of this revision, with the
  refusal for opaque domains and the bitflag opt-in). The extremes are compile-time data inside a constant with no API
  surface of their own: nothing on the type changes with them, so the flag changed nothing visible. Its refusal for
  opaque domains repeats what an `unwrap()` in a constant reports at the use.
- **`DOMAIN` alone beside callbacks, `MIN`/`MAX` left out.** Implemented first (`2a0bf01`) so that existing types with a
  domain and callbacks kept compiling, and removed (`0673f12`). It published part of the set, and `DOMAIN` alone
  misstates the validation where callbacks reject more: a type with a domain has all three or none.
- **The default flag as an error where `MIN` and `MAX` cannot be found** (the rule until 2026-12-12, as `counter`'s
  `FIRST` is). Every type with `valid` callbacks or a domain typekin cannot bound had to write
  `without = domain_consts`; then the default left the three out there, and only an explicit `with` failed (until
  2026-12-17, when the flag went).
- **Nothing without a domain, and an explicit `with = domain_consts` an error there** (the rule until 2026-12-12;
  `u32::MAX` serves). An unvalidated wrapper then lacked the constants every validated one has.
- **Searching for float extremes of lens or `mul` domains.** Their truth changes between breakpoints; a search over all
  values is too slow, and a guess could publish a non-member.
- **Extremes on bitflag value types only on request** (until 2026-12-17; superseded). Collided with variant constants of
  those names while the constants were inherent; numeric extremes of a flag set are rarely asked for, but inside the
  domain they cost no name and no API, so no request is needed.
- **`-0.0` as the `MIN` of `0.0..=1.0`** (strict total order). Surprising when printed and different from `Default`; the
  zeros compare equal.

## Consequences

- Every integral and float type with a domain typekin can bound carries `min()`, `max()`, and `text()` in its domain,
  and every one without a domain (and without callbacks) `min()` and `max()`, in every expansion mode, `nominal` and
  bitflag value types included. A type with `valid` callbacks or a domain typekin cannot bound has none of them; a
  consumer's `const { T::DOMAIN.min().unwrap() }` fails to compile there.
- `with = domain_consts` and `without = domain_consts` are unknown flags.
- Code that wrote `Port::MIN` writes `Port::DOMAIN.min().unwrap()` (or the fully qualified trait path); generic code
  bounds on `IntKin`/`FloatKin` instead of `Bounded`, which leaves the facet crate (ADR 0038). No compatibility aliases
  (AGENTS.md).
- User items named `MIN`, `MAX`, or `DOMAIN` on a typekin type no longer conflict.
