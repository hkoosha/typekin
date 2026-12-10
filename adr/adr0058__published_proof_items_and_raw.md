# ADR 0058: Published proof items and a fixed `raw()`

- Status: Accepted; `without = within_source` superseded by ADR 0066; `fn_*` opt-outs superseded by ADR 0067;
  `WITHIN_LAX` removed by ADR 0071
- Date: 2026-12-09
- Related: `typekin-macros/src/integral/within.rs` (`make_within_source`, `within_read_fn`, `domain_source_raw`,
  `per_width_const`), `typekin-macros/src/integral/cfg.rs` (`IntegralName::RawFn`, `WithinRaw`, `WithinForm`,
  `WithinNoForm`, `WithinTable`, `WithinLax`, `WithinReadFn`), `typekin-macros/src/integral/items.rs` (`make_fn_raw`),
  `typekin-macros/src/text/maker.rs` (`TextName::RawFn`, `SourceValues`, `SourceLax`, `SourceLength`, `SourceChars`,
  `SourceOwner`, `raw_fn`, `make_typekin_source`), `typekin-macros/src/duration.rs` (`DurationName::RawFn`),
  `typekin-macros/src/bytes.rs` (`BytesName::RawFn`), `typekin-macros/src/packed.rs`; ADR 0024, ADR 0040, ADR 0042, ADR
  0045, ADR 0049, ADR 0056, ADR 0057

## Context

Typekin's proofs read what another type publishes about itself, often from another crate: a `Within`, `typekin`, or
`Rescale` friend reads its source's form, table, and raw type; a packed record reads its fields' and builds them from
stored bits; a text `typekin` friend reads its source's literals, length, characters, and owner. These items were `pub`
(another crate must reach them) but named `__TYPEKIN_WITHIN_V1_*`, `__TYPEKIN_TEXT_V1_*`, `__typekin_within_v1_raw`, and
`__typekin_within_v1_read`, and `#[doc(hidden)]`: public API pretending to be internal.

The raw read had its own hidden accessor because `raw()` could be removed (`without = fn_conv_raw`) or renamed
(`get_raw = PATH`, which generated code also called to read the value), and generated code may not call a function the
user can take away.

## Decision

- **`raw()` is mandatory and named `raw`** on every single-field wrapper: integral and float (`const fn raw(self) -> P`,
  so also bitflag value types and packed records), duration (`raw(self) -> Duration`, formerly `get`), bytes
  (`raw(self) -> [u8; N]`, formerly `to_bytes`; `bytes(&self)` stays), and text. A `Copy` field comes by value, any
  other by reference: a `&'static str` text gives `raw(self) -> &'static str`, an owned text (`String`, `Box<str>`,
  `Arc<str>`) lends `raw(&self) -> &str`, `const` where its `as_str` is; `&str` rather than `&String` is the same type
  for every owner and exposes no capacity. `without = fn_conv_raw` and `get_raw` are removed; generated code reads the
  value through `Self::raw`.
- **The published items are documented public items on the type**, without `__`, `V1`, or `#[doc(hidden)]`:
  - integral (unless `without = within_source`): `WITHIN_RAW: (bool, u32)`, `WITHIN_FORM` (per pointer width where it
    differs), `WITHIN_NO_FORM: &'static str`, `WITHIN_TABLE: Option<[bool; 256]>`, `WITHIN_LAX: bool`, and
    `within_read(raw) -> Option<Self>`. Consumers read the raw value with `raw()`; the separate raw accessor is gone.
  - text: `TEXT_VALUES`, `TEXT_LAX`, `TEXT_LENGTH`, `TEXT_CHARS`, `TEXT_OWNER` (its doc lists the owner indices,
    generated from `TextOwner`).
- **`within_read` stays a function of its own**: it is not `try_make(raw).ok()`, since under `enforcement = lax` it
  validates only with debug assertions, as a packed record's reads promise.
- **The literal macro's plumbing keeps `__`**: the exported `macro_rules!`, the guard, and a text's `__typekin_literal`,
  `__typekin_literal_proven`, and `__{Type}Literal` exist only for the macro's expansion in the caller's crate (ADR
  0057).

## Consequences

- Every wrapper exposes its value; there is no opaque wrapper. A type that must not reveal its number is not a typekin
  wrapper over that number.
- The items a consumer's proof reads are part of each type's documented API and appear in rustdoc. A user item named
  `raw`, `within_read`, `WITHIN_*`, or `TEXT_*` on a typekin type now collides with the generated one.
- Duration's `get` and bytes' `to_bytes` are now `raw`; callers rename them.
- Expansions of every wrapper change: the published items lose `#[doc(hidden)]` and gain docs, and
  `__typekin_within_v1_raw` is gone.

## Rejected alternatives

- **A `{Type}Proof` module holding the items, its name configurable.** A consumer only sees the source as written
  (`Port`) and cannot resolve where it lives, so it would read `PortProof::…` and every consumer would import
  `PortProof` beside `Port` or name the source by its path. A proc macro cannot place the module at the crate root (only
  `#[macro_export]` macros go there) and a consumer could not name another crate's root anyway. Associated items are
  reached through the type itself, with no import.
- **A trait linking the type to its proof items** (`<Port as Published>::Proof`): the trait would have to live in a
  crate every consumer depends on. The runtime is never a required dependency, and a new required crate would be one in
  all but name.
- **A restricted `raw` (`raw = pub(crate) | … | None`)**: a crate-private `raw` serves same-crate consumers only, a
  consumer cannot see the setting to report it (rustc's privacy error instead), and every other way the value leaves the
  type (`core_int` forwards, conversions, formatting, Serde, the runtime's `Typekin::raw`) would need the same
  restriction. Hiding the number is not what a wrapper is for.
- **Reading the value through `From`/`Into`** (`From<Self> for P`, made mandatory): typekin does not rely on it, and
  `From` and `Into` stay the user's (the `into` flag).
  - The consumer does not know the source's raw type, only the tokens it wrote (`Percent`, not `u8`), and a wrapper
    implements `Into` for every lossless target (`u16`, `u32`, …), so `Into<_>` is ambiguous. Inference can be anchored
    on a published constant of the raw type (`fn read<S: Into<R>, R>(s: S, _: R) -> R`), which works but is a workaround
    for what `raw()` states directly.
  - Packed `make` and `with_*`, a `Within` friend's `of`, and the literal macro's constants read the value in `const`
    contexts on stable. A trait method is `const`-callable only on nightly (`const_trait_impl`, `const_convert`); an
    inherent `const fn` is the only stable way.
  - For a text, `Into` consumes the owner, while `raw()` lends `&str`.
- **The runtime's `Typekin::raw`** (`<Src as Typekin>::raw(x)`, its `type Raw` naming the raw type): it exists only
  under `with = rt`, and the runtime is never a required dependency, so proofs cannot rely on it. It is also a trait
  method, `const`-callable only on nightly.
