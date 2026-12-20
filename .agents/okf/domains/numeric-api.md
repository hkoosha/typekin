---
type: domain
title: "Numeric methods and conversions"
description: "Float restrictions, casts, losslessness, grouped forwards and bit access."
sources:
  - resource: "typekin integral cast, forward and float emitters; ADRs 0004, 0018 and 0022"
---
# Numeric methods and conversions

## Float API and reductions

- Floats accept only the `int`, `point`, and `checked` overlays and reject integer-only flags (`bit_access`, `core_bits`
  … `core_strict`, `core_ascii`, bitwise operators, binary/octal/hex formatting, `non_zero`, `proven`,
  `max_proof_budget`; `storage` other than `default`). `point` dispatches on its field's type. Float-only flags
  (`core_float`, `float_math`, `sum`, `product`) are rejected on integers; `fmt_exp_lower`/`fmt_exp_upper` are opt-in
  for integers. Float `Sum`/`Product` fold from the first item, as `core` computes them, and yield `+0.0`/`1.0` for no
  items (`core`'s empty sum is `-0.0`, which a domain admitting `+0.0` but not `-0.0` would reject).

## Conversion bounds

- Float-to-integer `try_into_*` use the `as` round trip alone when the target's `MAX` is exact in the float and add
  `r < 2^bits` otherwise (per pointer width for `usize`/`isize`); `as` alone would saturate or round. Integer-to-float
  conversions are `into_*` where every value is exact and otherwise `try_into_*` with the round trip plus `t < 2^bits`,
  because `MAX` can round up and saturate back. Bounds are emitted as exact decimal literals (`f32::INFINITY` for
  `2^128`).
- Lossless conversions (`into_*`, `From`, the lossless `try_into_*`) are decided per pointer width against every value
  the wrapper can hold: the raw type's range, or with a private value field the bounds of the API domain's `Within` form
  (`Maker::held`; `refine` does not narrow them). A visible field or a domain without a form keeps the raw type's
  conversions. The trait impls sit on the primitive (`From<W> for u8`, `TryFrom<W> for u8`; ADR 0018), and core's
  blanket impls give the wrapper `Into` and `TryInto`; there is no ingress `TryFrom<u8> for W` (`try_make` is that API).

## Forward groups

- Generated functions that forward to a `core` function (text: a `String` method) come in groups, and only a group has a
  flag (`core_bits` and the other integer groups, `core_float`, `float_math`, `core_ascii`, `checked_all`; text: the
  owner decides): there is no per-function removal (ADR 0022). A trait flag holds its inherent functions (`into`: `From`
  on the primitive and `into_*`; `try_into`: `TryFrom` and every `try_into_*`), and `of`, `try_of`, `make`, `try_make`,
  `_or_panic`, the layout assertions, and `#[repr(transparent)]` have no flag (ADR 0022). Generated code never calls
  these public functions; it uses the raw value or field, so turning a group off still compiles. Constants (`BITS`) stay
  with their family flag.
- The integer forwards come in groups, one table each (ADR 0018): `core_bits` (bit queries and operations, `BITS`),
  `core_bytes` (byte order), and `core_math` (`abs`, `pow`, `div_euclid`, `midpoint`, …) are on by default;
  `core_wrapping`, `core_saturating`, `core_overflowing`, and `core_strict` are opt-in; the restricted overlays turn
  them all off (`SATURATING_OFF`). The operators' checked forms follow the operators and `checked_all`, not a group.
  `bit_access` (unsigned only) has the parts `byte{i}`, `word{i}`, `dword{i}`, `qword{i}` and no halves, and its impl is
  emitted only when it has a part.
- `with = core_ascii` (opt-in, `u8` only; an error elsewhere) forwards `u8`'s stable ASCII methods from the `CORE_ASCII`
  rows; the case conversions return a validated `Self`.

For float math providers see [constness](constness.md). For the underlying set and trust assumptions see [numeric domains](numeric-domains.md) and [proof safety](../governance/proof-safety.md).
