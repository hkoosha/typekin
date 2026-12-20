---
type: domain
title: "Numeric methods and conversions"
description: "Float restrictions, casts, losslessness, grouped forwards and bit access."
sources:
  - resource: "typekin integral cast, forward and float emitters; ADRs 0004, 0018, 0021 and 0022"
---
# Numeric methods and conversions

## Float API and reductions

- Floats accept only the `int`, `point`, and `checked` overlays and reject integer-only flags (`bit_access`, `core_bits`
  … `core_strict`, `core_ascii`, bitwise operators, binary/octal/hex formatting, `non_zero`, `proven`,
  `max_proof_budget`; `storage` other than `default`). `point` dispatches on its field's type. Float-only flags
  (`core_float`, `float_math`, `sum`, `product`) are rejected on integers; `fmt_exp_lower`/`fmt_exp_upper` are opt-in
  for integers. Float `Sum`/`Product` fold from the first item, as `core` computes them, and yield `+0.0`/`1.0` for no
  items (`core`'s empty sum is `-0.0`, which a domain admitting `+0.0` but not `-0.0` would reject).
  Validate only the final raw result for ordinary folds. For a reporting fold under `checked`, validate each step
  and stop at the first failure. Both forms validate the empty result.

## Conversion bounds

- Checked `f64` to `f32` narrowing accepts infinities and NaN; a finite input must survive a round trip. Do not
  promise preservation of the NaN sign or payload.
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
  Fallible target impls and named `try_into_*` methods use error `()`. The named methods include lossless targets;
  Rust supplies their infallible `TryFrom` blanket impl from `From`. An independent fallible impl for that pair
  requires opting out of the lossless group.

## Forward groups

- Select forwards by group, never by individual method (ADR 0022). A trait flag also controls the named conveniences
  (`into`: `From` on the primitive and `into_*`; `try_into`: fallible `TryFrom` and every `try_into_*`). Constants such
  as `BITS` stay with their family. `of`, `try_of`, `make`, `try_make`, `_or_panic`, layout assertions and
  `#[repr(transparent)]` have no independent flag. Generated code must not call a method that can be removed separately
  from its caller. Use the guaranteed raw access or field instead.
- Forward safe primitive operations with the primitive's semantics, independent of the operator overlay. Validate every
  wrapper result or establish its validity by proof. Do not expose unchecked mutation or shadow a standard trait method
  with an inherent method. For example, ordered floats get `min`, `max` and `clamp` from `Ord`.
- Keep a forward's checked counterpart in the same group and at the same constness. Use core's checked row where one
  exists. `CheckedForm::Generated` supplies `checked_{name}` for eligible `Self` results, guarding primitive panics
  before the call and returning `None` on validation failure. Do not synthesize it for constructors, `strict_*`, float
  `clamp`, raw, tuple or already optional results. Shared traits supply these methods as a group; inline forwards get
  generated counterparts when failure is possible before proofs or `checked_all` is set (ADR 0021).
- The integer forwards come in groups, one table each (ADR 0018): `core_bits` (bit queries and operations, `BITS`),
  `core_bytes` (byte order), and `core_math` (`abs`, `pow`, `div_euclid`, `midpoint`, …) are on by default;
  `core_wrapping`, `core_saturating`, `core_overflowing`, and `core_strict` are opt-in; the restricted overlays turn
  them all off (`SATURATING_OFF`). The operators' checked forms follow the operators and `checked_all`, not a group.
  `bit_access` (unsigned only) numbers `byte{i}`, `word{i}`, `dword{i}`, `qword{i}` from the least significant end
  regardless of byte order, without separate high and low halves. Emit the impl only where a part exists.
- `with = core_ascii` (opt-in, `u8` only; an error elsewhere) forwards `u8`'s stable ASCII methods from the `CORE_ASCII`
  rows; the case conversions return a validated `Self`.

For float math providers see [constness](constness.md). For the underlying set and trust assumptions see [numeric domains](numeric-domains.md) and [proof safety](../governance/proof-safety.md).
