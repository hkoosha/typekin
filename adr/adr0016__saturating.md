# ADR 0016: `saturating`, arithmetic that stops at the domain's bounds

- Status: Accepted (implemented)
- Date: 2026-12-02 (revised 2026-12-10; 2026-12-17: a later overlay with a say about the operators brings them back)
- Related: `typekin-macros/src/lib.rs` (`saturating`), `typekin-macros/src/integral/overlay.rs`
  (`OverlayKind::Saturating`, `Arithmetic::Saturating`), `typekin-macros/src/integral/flags.rs`
  (`IntegralFlag::UNSATURATED`, `SATURATING_OFF`), `typekin-macros/src/integral/cfg.rs` (`Cfg::settle_flags`,
  `Cfg::settle_step`), `typekin-macros/src/integral/compute.rs` (`Maker::saturated`, `Maker::plan_saturation`),
  `typekin-macros/src/integral/items.rs` (`Maker::clamped_to_domain`), `typekin-macros/src/integral/proof.rs`
  (`Maker::has_proven`), `typekin-macros/examples/my_saturating.rs`, `typekin-macros/src/ztests/e2e/test_saturating.rs`,
  `typekin-macros/src/ztests/e2e/test_saturating_asm.rs`, `typekin-macros/src/ztests/e2e/asm_case_saturating.rs`; ADR
  0003, ADR 0005, ADR 0006, ADR 0008, ADR 0009, ADR 0012, ADR 0014, ADR 0019, ADR 0020, ADR 0021, ADR 0026, ADR 0027,
  ADR 0038, ADR 0040

## Context

A volume, a brightness, or a health bar is a quantity whose arithmetic should stop at the ends of its range: `90 + 20`
is the loudest volume, not a panic, an error, or a wrapped value. Consumers write
`try_make(a.raw().saturating_add(b.raw())).unwrap_or(MAX)` by hand, or `make_clamped` around the raw sum, and restate
the domain each time. The primitive's own `saturating_*` stops at the primitive's bounds, which a `1..=100` volume never
reaches; `Saturating<T>` storage stops there too and adds nothing over the primitive's methods.

## Decision

- **An overlay**, `saturating`: a `OverlayKind::Saturating` row of `OVERLAYS` with its own arithmetic,
  `Arithmetic::Saturating` (ADR 0014). It is selected by `overlay = saturating` and by the fixed-overlay entry point
  `#[typekin::saturating(..)]`. It is linear: `counter` and `step` may stand beside it in an overlay list, and `point`
  or `nominal` after it keep its arithmetic. Floats reject it, as they reject every overlay but `int`, `point`, and
  `checked`.
- **What it computes** (`Maker::saturated`, inside the one writer `Maker::compute`, ADR 0020): the primitive's
  `saturating_add`/`sub`/`mul`/`div` (`saturating_neg` for `Neg`), then a clamp to the hull `lo..=hi` of the accepted
  domain (`refine` where given, ADR 0006): `if raw < lo { lo } else if raw > hi { hi } else { raw }`. It is `const`, and
  the test of an end that is the raw type's own `MIN` or `MAX` is left out. Without a domain the hull is the primitive's
  range and only the `saturating_*` call is written. The hull, found per pointer width, and the clamp statement are the
  ones `make_clamped` uses (ADR 0027); widths whose ends differ get their own `#[cfg(target_pointer_width)]` clamp
  statement (ADR 0003).
- **It is exact.** Let `x` be the exact result and `[a, b]` the primitive's range, which contains the hull `[lo, hi]`.
  `saturating_*` yields `clamp(x, a, b)`, and `clamp(clamp(x, a, b), lo, hi) = clamp(x, lo, hi)` because
  `a <= lo <= hi <= b`: the result is the exact result clamped into the domain, also where the primitive overflowed.
  `saturating_div` also covers signed `MIN / -1`.
- **No result fails validation.** The body says it cannot fail, so `translate` gives the plain form (`Self`, never a
  `Result`) with and without the `checked` overlay (ADR 0008), and the result builds through `_proven`, which keeps its
  `debug_assert!`; a type with a saturating slot has `_proven` under `checked` too (`Maker::has_proven`, ADR 0005). The
  operator forms carry the "Cannot fail validation" doc line.
- **Division by zero** is the only failure, and it fails as division does: a panic with rustc's message by default (ADR
  0009), no result under `checked`, so that form returns the `Result`. A same-type divisor of a domain without zero at
  every width (and a private value field) cannot be zero: no test is written and the form stays plain under `checked`
  too.
- **Requirements**, checked once the slots are known (`plan_saturation`): where a slot saturates and there is a domain,
  the accepted domain must be one interval at every pointer width, without `valid` callbacks. Otherwise expansion fails
  at the first callback, else at the domain (the `refine` set where given):
  `` `saturating` clamps into the domain, but the domain is not one interval `` (holes, `mul`),
  `` … but the domain uses `count_ones` `` (a lens), `` … but `valid = is_odd` is opaque ``.
- **Operators**: `+`, `-`, `*`, `/`, their assignments, and signed `Neg`. A clamped remainder or bit pattern means
  nothing, so the preset turns `%` and the bitwise operators off (`UNSATURATED`); they are preset flags, which no `with`
  names, so no configuration brings them back (ADR 0014). The preset also turns off what `sequential`'s turns off
  besides operators (`SATURATING_OFF`: `self_bit`, `bit_access`, `core_*`), which `with` re-enables, and leaves the own
  primitive no built-in capability: `friend = _(u8) -> Math` brings back `+ u8` (ADR 0024). Every right-hand side of a
  slot, `Math` friends and the own primitive included, saturates the same way (ADR 0020).
- **`checked_*` forms** keep `core`'s meaning, as for every overlay: checked arithmetic, `None` on overflow, then
  validation (ADR 0021).
- **`Step`** (the `step` overlay beside `with = nightly`, ADR 0014) stops at the domain's ends: a saturating step never
  fails, so `[saturating, step]` is accepted under `checked` too (ADR 0019).
- `Within` (ADR 0026), `Rescale` (ADR 0027), storage (enum, narrow, niche; ADR 0012), and `facet` (ADR 0038) are unchanged:
  under `with = external` the operators stay generated, as under `sequential`.

``` rust
#[typekin::saturating(domain = 1..=100)]
struct Volume(u8);

let loud = Volume::try_make(90).unwrap();
let quiet = Volume::try_make(5).unwrap();
let step = Volume::try_make(20).unwrap();
assert_eq!(loud + step, Volume::MAX);
assert_eq!(quiet - Volume::try_make(10).unwrap(), Volume::MIN);
assert_eq!((quiet + step).raw(), 25);
assert_eq!(loud.checked_add(step), None);
```

### Limits

- `saturating` never has `%` or a bitwise operator, and no `with` names them. A later overlay that has a say about them
  (`int`, `wrapping`) brings them back, but with its own arithmetic: the type is then no longer saturating (ADR 0014).
- Under `checked`, assignment operators stay off (and an explicit `with = assign` is an error), as for every overlay,
  although a saturating `+=` cannot fail: `settle_panic_at` decides for the wrapper before the slots exist.
- `abs` is a `core_math` forward (off by default under this preset); re-enabled, it calls `abs` and validates as on
  every overlay rather than saturating.
- A `/` that reports no result (under `checked`) builds through `_or_err`, which validates the clamped result again; the
  check is redundant, not wrong.

## Evidence

On the default enum storage (ADR 0012), opt-levels 1, `s`, and `z` keep the storage's write test of the clamped result
(LLVM does not carry the clamp's range through the `cmov`); from opt-level 2, and on primitive storage at every level, a
saturating `+` or `*` is exactly the hand-written `saturating_*` and clamp (`asm_case_saturating.rs`, checked by
`test_saturating_asm.rs`; method in ADR 0040).

## Rejected alternatives

- **`Saturating<T>` storage**, as `wrapping` once used `Wrapping<T>`: it saturates at the primitive's bounds only, its
  operators are not `const`, and storage would add a rewritten field for nothing the clamp needs.
- **Clamping the exact result in a wider type**: `u128`/`i128` have none, and the primitive's saturation followed by the
  clamp is already exact.
- **Domains with holes**, saturating to the nearest valid value: "nearest" has no single answer between two intervals,
  and a lens or `mul` would need a search at run time.
- **A clamped `%` and bitwise operators**: a remainder or bit pattern outside the domain has no nearer valid value that
  means anything.
- **`%` and the bitwise operators as flags `with` turns on, an error under `saturating`** (`with = math_rem`), while
  other overlays let `with` re-enable the operators they turn off. Operators are preset flags no `with` names (ADR
  0014), so there is no request to deny.

## Consequences

- Example `examples/my_saturating.rs` and its expansion `my_saturating_exp.rs`.
