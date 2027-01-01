---
type: domain
title: "Integral overlays"
description: "Layer resolution, arithmetic, counter, clamping, limit and checked behavior."
sources:
  - resource: "typekin integral overlay and configuration tables; ADRs 0008, 0014, 0016, 0021 and 0027"
---
# Integral overlays

## Layers and defaults

- Accept one overlay or a list; reject a duplicate at its second occurrence. An empty body is optional. A
  fixed-overlay entry point accepts only its own overlay, whose body then belongs to that layer, and `unsafe`
  (`Overlays::extend_fixed`); other combinations belong on the family macro.
- Integral overlays are layers (ADR 0014), like a layered filesystem: the base is typekin's defaults, each overlay in
  order applies its settings, and for each setting it either has a say (on, off, or a value) or none (the layer below
  shows through). Its body's `with`/`without` belongs to its layer, on top of its own settings; the root
  `with`/`without` is the top layer. A later overlay with a say brings back what an earlier one removed
  (`[point, circular]` is circular, `[circular, point]` keeps only `-`, `[nominal, int]` gets int's operators and
  ordering but keeps nominal's conversion and formatting removals). Conflicts are checked on the resolved result, at the
  overlay that set the later of the two (a counter API with circular arithmetic). An empty list inherits defaults;
  `int` actively selects primitive arithmetic and restores the full operator set. `sequential` checks overflow in every
  build. `wrapping` wraps with linear ordering; `circular` and `delta` wrap without it. Arithmetic does not change
  storage, and a [storage overlay](storage.md#representation-selection) (`niche_storage`, …) changes only storage, in
  any position; of several, the last wins. `point`, `limit`, and `nominal` inherit arithmetic; `nominal` keeps identity (construction, `raw()`, `Eq`,
  `Hash`). Only the effective `circular` arithmetic has `precedes`, not `delta`. Circular values keep representation
  conversions but cannot have linear ordering, counter operations, or `Step`.
  Which operators, `map`, the counter API, the clamping constructors, and `range` exist is the overlays' alone (ADR
  0014): their flags are overlay-only flags, which `with`/`without` cannot name; each `OverlaySpec` row gives every flag
  its say (on, off, or none).
- The overlay `unsafe` (also `Unsafe`) lets the type's generated code use `unsafe`, unless
  [`TYPEKIN_UNSAFE`](../governance/configuration.md#unsafe-code-precedence) overrules it. It has no say on arithmetic,
  flags or storage, its position does not matter, and no type has it by default. Integral and float types take it
  beside their other overlays, and fixed-overlay entry points beside their own. `text`, `packed` and the root of
  `bitflag` take only it, without `with`/`without` (`parse_unsafe_overlay`); a bitflag's nested `integral = [..]`
  rejects it, since the root's covers the value type.
- `Overlays::beyond_storage` finds the first overlay that is more than a storage choice, for sites that take only those.

## Saturation and clamping

- `saturating` (ADR 0016; integers only) saturates `+`, `-`, `*`, `/`, their assignments, and `Neg` at the
  domain's bounds: `Maker::compute` writes the primitive's `saturating_*`, then a clamp to the hull per pointer width
  (`Maker::saturation`, `clamped_to_domain`; the test of an end that is the raw type's own is left out), and the result
  builds through `make_proven` with and without `checked`, so the form is never a `Result` except for a division whose
  divisor may be 0, which fails as division does. Exclude zero only for a same-domain divisor when the type controls
  construction and every width excludes zero, never on that basis for arbitrary friends. Require one interval at every
  width without callbacks. Report an error at the first callback, otherwise at the domain. The overlay enables
  `+`, `-`, `*`, `/` and disables `%`, bitwise operators (`UNSATURATED`) and the same groups as `sequential`
  (`RESTRICTED_METHODS`). `checked_*` forms keep core's checked arithmetic and validate;
  `Step` (the `step` overlay) stops at the domain's ends.
- `make_clamped` and `from_f64_clamped` are overlay-only (ADR 0027). Require one known linear interval at every pointer
  width. Nominal and circular roles, bitflag values and packed records
  have neither. Preserve members, clip out-of-range inputs to the corresponding endpoint, and build without a second
  validation behind a `debug_assert!`. Float `make_clamped` needs a NaN-free `ResolvedFloatDomain::interval` and uses
  its representable endpoints. It panics on a NaN input, so `checked` omits it.
- Integer `from_f64_clamped` rounds to nearest with ties away from zero regardless of the rescaling `round` setting,
  saturates to the raw integer type, then clips to the domain's interval. Infinities reach the corresponding endpoints.
  Only NaN returns `None`.

## Counter and limit

- `counter` is `sequential` without `+`, `-`, and `Neg`, and it turns on the counter API (`COUNTER`: `FIRST`, `next`,
  `saturating_next`, `checked_next`; overlay-only flags no `with` names), in an overlay list beside the others; circular
  arithmetic in the resolved result rejects it (`[counter, sequential]` is sequential with the counter API). `FIRST` is
  the least value of the validation's `Within` form at each pointer width, built without validation; a validation
  without a form (callbacks) is an error. `next` is `self + 1` with checked arithmetic whatever the overlay's,
  validated, and fails as an operator does with and without `checked`; it skips validation only when the domain is one
  interval up to the type's maximum at every width (`successor_closed`, a sound over-approximation with exhaustive
  `u8`/`i8` tests). `saturating_next` returns `self` and `checked_next` returns `None` where `next` fails; neither
  panics on a failure nor changes its signature with `checked` (ADR 0021). All three are const by `Konsts::Value`, which
  makes the validating helpers const too.
- `limit` is `int` without operators (`ADDITIVE_MATH` beside the restricted math), `Neg`, `core_*`, and the fallible
  conversions (`FALLIBLE_CONVERSIONS`: `TryFrom`, every `try_into_*`). It keeps linear ordering, the lossless
  conversions, and comparison with its primitive (its `OverlaySpec::primitive` is `Rel`). Like `point` it selects no
  arithmetic.

## Checked results

- The `checked` overlay (ADR 0008) sets `PanicAt::Nothing`: generated code reports failures rather than panicking.
  It selects no arithmetic and its position in the list does not affect reporting. Bitflag's `integral = [..]` takes
  only storage overlays. Reporting operators return `Result<T, Option<Raw>>` (`error = Name`: `Result<T, Name>`)
  through `or_err(Option<Raw>)` (`Some(raw)` invalid, `None` no result). `Maker::compute` checks failures in every
  build, including primitive and sequential overflow, division by zero, and ordinary signed `MIN / -1`. Wrapping still
  wraps. Validate ordinary `Self` results without optional closure proofs; saturation proves validity by construction
  (above). This guarantee does not cover code inside a caller's callback.
- A fixed-signature function cannot change its return type to report failure. `translate` omits forms that would have
  to panic, including `map`, assignments and affected primitive forwards. `try_of` still accepts every `Make` friend;
  `of` remains only for `Within` friends, whose construction cannot fail. The inline `Within` trait's
  `make` builds through `within`, while `Make` has `try_make` alone. `Sum` and `Product` report through `Result`.
  Explicit assignments, `proven`/`prove`, `default_or_panic` and `float_math` conflict with `checked`.

See [operators](operators.md), [Step and nightly features](constness.md), [float restrictions](numeric-api.md) and [failure reporting](../governance/errors.md).
