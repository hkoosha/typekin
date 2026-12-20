---
type: domain
title: "Integral overlays"
description: "Layer resolution, arithmetic, counter, clamping, limit and checked behavior."
sources:
  - resource: "typekin integral overlay and configuration tables; ADRs 0008, 0014, 0016, 0021 and 0027"
---
# Integral overlays

## Layers and defaults

- Overlay bodies are optional when empty.
- Integral overlays are layers (ADR 0014), like a layered filesystem: the base is typekin's defaults, each overlay in
  order applies its settings, and for each setting it either has a say (on, off, or a value) or none (the layer below
  shows through). Its body's `with`/`without` belongs to its layer, on top of its own settings; the root
  `with`/`without` is the top layer. A later overlay with a say brings back what an earlier one removed
  (`[point, circular]` is circular, `[circular, point]` keeps only `-`, `[nominal, int]` gets int's operators and
  ordering but keeps nominal's conversion and formatting removals). Conflicts are checked on the resolved result, at the
  overlay that set the later of the two (a counter API with circular arithmetic). No overlay is not `int` (an empty
  list). `sequential` uses checked arithmetic; `circular`, `delta`, and `wrapping` wrap, on ordinary storage. `point`,
  `limit`, and `nominal` have no say about arithmetic; `nominal` keeps only identity (construction, `raw()`, `Eq`,
  `Hash`). Fixed-overlay entry points do not accept `overlay`. `circular` always has `precedes`; `delta` never does.
  Which operators, `map`, the counter API, the clamping constructors, and `range` exist is the overlays' alone (ADR
  0014): their flags are overlay-only flags, which `with`/`without` cannot name; each `OverlaySpec` row gives every flag
  its say (on, off, or none).

## Saturation and clamping

- `saturating` (ADR 0016; integers only) saturates `+`, `-`, `*`, `/`, their assignments, and `Neg` at the accepted
  domain's bounds: `Maker::compute` writes the primitive's `saturating_*`, then a clamp to the hull per pointer width
  (`Maker::saturation`, `clamped_to_domain`; the test of an end that is the raw type's own is left out), and the result
  builds through `_proven` with and without `checked`, so the form is never a `Result` except for a division whose
  divisor may be 0 (a same-type divisor of a domain without 0 may not), which fails as division does. The accepted
  domain must be one interval at every width without `valid` callbacks (an error at the first callback, else the
  domain). It turns on `+`, `-`, `*`, `/` and turns off `%` and the bitwise operators (`UNSATURATED`), and what
  `sequential` turns off besides (`SATURATING_OFF`). `checked_*` forms keep core's checked arithmetic and validate;
  `Step` (the `step` overlay) stops at the domain's ends.
- `make_clamped` and `from_f64_clamped` (overlay-only flags, ADR 0027) exist where the accepted domain is one interval
  at every pointer width (floats: `ResolvedFloatDomain::interval`, NaN excluded; `from_f64_clamped` is integer-only),
  and nowhere else. `nominal`, circular overlays, and bitflag value types have none. They build without validation
  behind a `debug_assert!`; float `make_clamped` panics on NaN, so the `checked` overlay leaves it out.

## Counter and limit

- `counter` is `sequential` without `+`, `-`, and `Neg`, and it turns on the counter API (`COUNTER`: `FIRST`, `next`,
  `saturating_next`, `checked_next`; overlay-only flags no `with` names), in an overlay list beside the others; circular
  arithmetic in the resolved result rejects it (`[counter, sequential]` is sequential with the counter API). `FIRST` is
  the least value of the validation's `Within` form at each pointer width, built without validation; a validation
  without a form (callbacks) is an error. `next` is `self + 1` with checked arithmetic whatever the overlay's,
  validated, and fails as an operator does with and without `checked`; it skips validation only when the domain is one
  interval up to the type's maximum at every width (`successor_closed`, a sound over-approximation with exhaustive
  `u8`/`i8` tests). `saturating_next` returns `self` and `checked_next` returns `None` where `next` fails; neither
  panics on a failure nor changes its signature with `checked` (ADR 0021). All three are const by `konst_value`, which
  makes the validating helpers const too.
- `limit` is `int` without operators (`ADDITIVE_MATH` beside the restricted math), `Neg`, `core_*`, and the fallible
  conversions (`FALLIBLE_CONVERSIONS`: `TryFrom`, every `try_into_*`). It keeps linear ordering, the lossless
  conversions, and comparison with its primitive (its `OverlaySpec::primitive` is `Rel`). Like `point` it selects no
  arithmetic.

## Checked results

- The `checked` overlay (ADR 0008) sets the internal `PanicAt::Nothing`: generated code may then panic on nothing. It
  selects no arithmetic and combines with any overlay in either order; bitflag's `integral = [..]` takes no overlay, so
  it has no checked form. Under it: operators output `Result<T, Option<Raw>>` (`error = Name`: `Result<T, Name>`)
  through the private `_or_err(Option<Raw>)` (`Some(raw)` invalid, `None` no result); `Maker::compute` checks every
  failure (`sequential` and `int` overflow, division by zero, `MIN / -1`), so the type's generated API cannot panic.
  Every operation result is validated (no closure proofs, no `_proven`, no `_or_panic` on validated types), except a
  `saturating` one, which is never invalid (above). A function never changes its signature with `checked`: one that
  would have to panic is omitted (`translate` returns `None`: `of` over every friend, leaving `try_of`, which every type
  has; `map`, assignments, validated `core_*` and `float_math` forwards, `ilog*` where division is checked), and
  `Sum`/`Product` are impls on the `Result`. A `Within` friend's `make` cannot fail (a `via` friend's included), so `of`
  stays for them: the protocol then declares a `Within` trait whose `make` builds through `_within`, while `Make` has
  `try_make` alone. Explicit assignments, `proven`/`prove`, and `float_math` are errors.

See [operators](operators.md), [Step and nightly features](constness.md), [float restrictions](numeric-api.md) and [failure reporting](../governance/errors.md).
