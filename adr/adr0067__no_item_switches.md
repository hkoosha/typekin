# ADR 0067: No switches for single generated items

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/integral/cfg.rs` (`IntegralFlag`, `FALLIBLE_CONVERSIONS`, `NOMINAL_OFF`,
  `Cfg::without_of`, `rt_conversions`), `typekin-macros/src/integral/items.rs` (`makes_raw`, `make_fn_conv_*`,
  `make_or_panic`, `make_fn_make_try`), `typekin-macros/src/integral/maker.rs` (`IntegralTarget::construct_storage`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`check_attributes`, `repr_transparent`), the `repr` flags of text, bytes,
  duration, and bitflag; supersedes the matching parts of ADR 0005, 0008, 0016, 0038, 0047, 0052, and 0058, and renames
  the flag of ADR 0034 and ADR 0039

## Context

Integral kept flags that switched one generated item on or off: `fn_make` (formerly `auto_of_raw`), `assertions`,
`repr`, `fn_conv_into`, `fn_conv_of`, `fn_conv_try_into_lossy`, `fn_conv_try_into_lossless`, `fn_or_panic`, and
`fn_try_make`; text, bytes, duration, and bitflag had their own `repr`. Checked against the tree on a plain
`struct W(u32)`: `without = fn_conv_into` and `without = fn_conv_try_into_lossy` broke typekin's own `Into` and
`TryInto` impls unless written beside `without = into` / `try_into`; `without = fn_or_panic` failed under the default
`hide_in` and otherwise asked the user to write `_or_panic` by hand, giving up `NonZero` storage, proofs, enum storage,
and `prove`; `fn_try_make` turned off the literal macro and the `Within` table check, and packed forced it on. The
owner's review: individual items are not configurable; profiles and trait flags decide what is generated.

## Decision

- The integral flags above and the `repr` flags of every family are gone; their names are unknown flags.
- `of`, `try_of`, `try_make`, `_or_panic`, and the layout assertions always exist; `make(raw)` exists on every
  unvalidated wrapper (its primitive is a `Make` friend), never on a validated one, also when the primitive is declared
  a `Math` friend (formerly `fn_make`'s default). A packed record's integral core has no `of` (`Cfg::without_of`), as
  before.
- Every wrapper is `#[repr(transparent)]`; an item's own `#[repr]` is an error ("typekin writes the item's `#[repr]`").
  `ItemAttr` keeps only derives.
- A trait flag holds its inherent functions: `into` is `Into` and every `into_*`, `try_into` is `TryInto` and every
  `try_into_*`. `FALLIBLE_CONVERSIONS` is `try_into` alone, `NOMINAL_OFF` lists `into`, and `rt` moves the conversions
  into `TryIntoPrim` wherever `try_into` is on.
- `as_ref_` is renamed `as_ref`; it stays beside `debug` and `hash` as a trait opt-out.

## Consequences

- A caller trims the API by profile (`nominal`, `limit`, `counter`, …) or by trait and group flag, not item by item.
- Custom validation is a `valid` callback; there is no hand-written `_or_panic`, so its diagnostics (hidden field,
  `NonZero` storage, `prove`) and the `FnOrPanic` gates in proofs and storage are gone.
- Default output is unchanged: every removed flag was on by default.

## Rejected alternatives

- **Keep `fn_make` and `fn_conv_of` for API trimming.** A profile already owns the API's shape; one flag per item is the
  surface ADR 0065 removed for forwards.
- **Drop `as_ref` too.** It is a trait impl like `Debug` and `Hash`, which keep their opt-outs.
