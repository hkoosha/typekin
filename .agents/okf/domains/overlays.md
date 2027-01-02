---
type: domain
title: "Integral overlays"
description: "Layer resolution, arithmetic, counter, clamping, limit and checked behavior."
sources:
  - resource: "typekin integral overlay and configuration tables; ADRs 0008, 0014, 0016, 0021 and 0027"
---
# Integral overlays

## Layers and defaults

- Accept one overlay or a list; reject a duplicate at its second occurrence. An overlay is only a name: it takes no keys
  and no braces. One parser reads the list for every family (`Overlays<F>`, over the family's `Flag`); a name is an
  `OverlayKind` (a role, a storage, `checked`, `step`, `unsafe`) or a `Feature` (a group of parts). A name that the
  macro doesn't know is an error at the name. A fixed-overlay entry point accepts its own overlay, `unsafe` and every
  feature (`Overlays::extend_fixed`); its own one comes first unless it is written elsewhere in the list. Other
  combinations belong on the family macro.
- Overlays are layers (ADR 0014), like a layered filesystem: the base is typekin's defaults, each overlay in order
  applies its settings, and for each setting it either has a say (on, off, or a value) or none (the layer below shows
  through). A *role* decides many settings and may turn parts off; a *feature* turns one group on. A later overlay with
  a say brings back what an earlier one removed (`[point, circular]` is circular, `[circular, point]` keeps only `-`,
  `[nominal, int]` gets int's operators and ordering but keeps nominal's conversion and formatting removals,
  `[nominal, number_format]` formats). Conflicts are checked on the resolved result, at the overlay that set the later
  of the two (a counter API with circular arithmetic). An empty list inherits defaults;
  `int` actively selects primitive arithmetic and restores the full operator set. `int` and `wrapping` have no say on
  `core_overflow`: `[core_overflow, int]` keeps it, and neither adds it. `sequential` checks overflow in every
  build. `wrapping` wraps with linear ordering; `circular` and `delta` wrap without it. Arithmetic does not change
  storage, and a [storage overlay](storage.md#representation-selection) (`niche_storage`, …) changes only storage, in
  any position; of several, the last wins. `point`, `limit`, and `nominal` inherit arithmetic; `nominal` keeps identity
  (construction, `raw()`, `Eq`, `Hash`). Only the effective `circular` arithmetic has `precedes`, not `delta`. Circular
  values keep representation conversions but cannot have linear ordering, counter operations, or `Step`.
- `range` and the counter API have no name: only `step` and `counter` turn them on, and only roles turn the counter off.
  Each `OverlaySpec` row lists the parts that the overlay has a say about (`PartSay`).

## Parts, features and `without`

- A *part* is one trait or one group of methods, or `konst`, which decides [what is `const`](constness.md). Each
  family's `Flag` enum has one table, `PARTS` (`machinery::flags::Part`), with the name, the `Group`, the default,
  whether a feature can turn it on, and whether only integers or only floats can have it. A feature is a group, or a
  part without a group. Names may be written like the trait (`snake_case_of`).
- `without` takes one name or a list, groups and parts. Reject an unknown or repeated name; accept a part that the type
  doesn't have. It is no layer: it applies once, after all overlays and after the defaults that the type can't have are
  gone (end of `Cfg::resolve`; what follows only removes more). A bitflag's nested `without` also wins over what the
  root turns on for the value type (`display`, `serde`).
- Remove exactly what is named and check nothing else (ADR 0022): `without = partial_eq` leaves `Eq`, which rustc
  reports. Generated code never calls a part that can be removed: read the field or `raw`, and call the primitive or a
  private helper of the carrier.
- An operator is one part with all right-hand sides; its assignment and checked form go with it (they have no slots
  then). Each assignment is a part of its own.
- Naming a feature is a request. If the type can have none of its parts, report it at the name (`Features::deny`, with the
  reason); otherwise the type gets what it can have. A part that is only on by default, or that a later role decided
  about, is dropped silently.
- `text`, `packed` and the root of `bitflag` have their own parts and take `unsafe` beside their features (`Resolved`).
  A bitflag's nested `integral = [..]` takes storage overlays and the features of integers, without `konst` and `error`
  (`ON_THE_ROOT`: the root's cover the value type) and the parts of `NOT_A_NUMBER`. `tree` has no overlays, and its
  `without` takes single derives.
- The overlay `unsafe` (also `Unsafe`) lets the type's generated code use `unsafe`, unless
  [`TYPEKIN_UNSAFE`](../governance/configuration.md#unsafe-code-precedence) overrules it. It has no say on arithmetic,
  parts or storage, its position does not matter, and no type has it by default. Every family takes it,
  and fixed-overlay entry points take it beside their own; a bitflag's nested `integral = [..]` rejects it, since the
  root's covers the value type.
- `Overlays::beyond_storage` finds the first overlay that is neither a storage choice nor a feature, for sites that take
  only those.

## Saturation and clamping

- `saturating` (ADR 0016; integers only) saturates `+`, `-`, `*`, `/`, their assignments, and `Neg` at the
  domain's bounds: `Maker::compute` writes the primitive's `saturating_*`, then a clamp to the hull per pointer width
  (`Maker::saturation`, `clamped_to_domain`; the test of an end that is the raw type's own is left out), and the result
  builds through `make_proven` with and without `checked`, so the form is never a `Result` except for a division whose
  divisor may be 0, which fails as division does. Exclude zero only for a same-domain divisor when the type controls
  construction and every width excludes zero, never on that basis for arbitrary friends. Require one interval at every
  width without callbacks. Report an error at the first callback, otherwise at the domain. The overlay enables
  `+`, `-`, `*`, `/` and disables `%`, bitwise operators and the same methods as `sequential`. `checked_*` forms keep core's checked arithmetic and validate;
  `Step` (the `step` overlay) stops at the domain's ends.
- `make_clamped` and `from_f64_clamped` are on by default (ADR 0027); only `without` names them. Require one known linear interval at every pointer
  width. Nominal and circular roles, bitflag values and packed records
  have neither. Preserve members, clip out-of-range inputs to the corresponding endpoint, and build without a second
  validation behind a `debug_assert!`. Float `make_clamped` needs a NaN-free `ResolvedFloatDomain::interval` and uses
  its representable endpoints. It panics on a NaN input, so `checked` omits it.
- Integer `from_f64_clamped` rounds to nearest with ties away from zero regardless of the rescaling `round` setting,
  saturates to the raw integer type, then clips to the domain's interval. Infinities reach the corresponding endpoints.
  Only NaN returns `None`.

## Counter and limit

- `counter` is `sequential` without `+`, `-`, and `Neg`, and it turns on the counter API (`NumericFlag::Counter`: `FIRST`,
  `next`, `saturating_next`, `checked_next`), in an overlay list beside the others; circular
  arithmetic in the resolved result rejects it (`[counter, sequential]` is sequential with the counter API). `FIRST` is
  the least value of the validation's `Within` form at each pointer width, built without validation; a validation
  without a form (callbacks) is an error. `next` is `self + 1` with checked arithmetic whatever the overlay's,
  validated, and fails as an operator does with and without `checked`; it skips validation only when the domain is one
  interval up to the type's maximum at every width (`successor_closed`, a sound over-approximation with exhaustive
  `u8`/`i8` tests). `saturating_next` returns `self` and `checked_next` returns `None` where `next` fails; neither
  panics on a failure nor changes its signature with `checked` (ADR 0021). All three are const by `Konsts::Value`, which
  makes the validating helpers const too.
- `limit` is `int` without operators, `Neg`, `core_*`, and the fallible conversions (`TryFrom`, every `try_into_*`). It keeps linear ordering, the lossless
  conversions, and comparison with its primitive (its `OverlaySpec::primitive` is `Rel`). Like `point` it selects no
  arithmetic.

## Checked results

- The `checked` overlay (ADR 0008) sets `PanicAt::Nothing`: generated code reports failures rather than panicking.
  It selects no arithmetic and its position in the list does not affect reporting. Bitflag's `integral = [..]` doesn't
  take it. Reporting operators return `Result<T, Option<Raw>>` (overlay `error`: `Result<T, {Type}Error>`)
  through `or_err(Option<Raw>)` (`Some(raw)` invalid, `None` no result). `Maker::compute` checks failures in every
  build, including primitive and sequential overflow, division by zero, and ordinary signed `MIN / -1`. Wrapping still
  wraps. Validate ordinary `Self` results without optional closure proofs; saturation proves validity by construction
  (above). This guarantee does not cover code inside a caller's callback.
- A fixed-signature function cannot change its return type to report failure. `translate` omits forms that would have to
  panic, including `map`, assignments and affected primitive forwards. `try_of` still accepts every `Make` friend; `of`
  remains only for `Within` friends, whose construction cannot fail. A `Within` friend's `make` builds through `within`.
  `Sum` and `Product` report through `Result`. Assignments, `proven` and `float_math` are left out under `checked`; naming
  `default_or_panic` or `max_proof_budget` beside it is an error.

See [operators](operators.md), [Step and nightly features](constness.md), [float restrictions](numeric-api.md) and [failure reporting](../governance/errors.md).
