# ADR 0018: Integral API surface

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-14)
- Related: `typekin-macros/src/integral/items.rs` (`make_fn_make`, `makes_raw`, `make_fn_make_try`, `make_map`,
  `make_fn_raw`, `make_fn_conv_into`, `make_fn_conv_try_into_lossless`, `make_fn_conv_try_into_lossy`,
  `ekran_bit_access_items`), `typekin-macros/src/integral/impls.rs` (`make_from_str`, `make_cast_impls`,
  `make_default`), `typekin-macros/src/integral/forward.rs`, `typekin-macros/src/zmachinery/zz_forward.rs` (`CORE_BITS`,
  `CORE_BYTES`, `CORE_MATH`, `CORE_WRAPPING`, `CORE_SATURATING`, `CORE_OVERFLOWING`, `CORE_STRICT`, `CORE_ASCII`),
  `typekin-macros/src/integral/cast.rs`, `typekin-macros/src/integral/maker.rs` (`Maker::held`),
  `typekin-macros/src/integral/flags.rs` (`IntegralFlag`, `FALLIBLE_CONVERSIONS`, `IntegralName::RawFn`),
  `typekin-macros/src/integral/cfg.rs` (`settle_default`), `typekin-macros/src/text/cfg.rs` (`TextName::RawFn`),
  README.md "The Catch", PHILOSOPHY.md "Panic and Fallibility Are Different Contracts"; ADR 0002, ADR 0003, ADR 0004,
  ADR 0005, ADR 0006, ADR 0007, ADR 0008, ADR 0009, ADR 0010, ADR 0011, ADR 0012, ADR 0014, ADR 0019, ADR 0020, ADR
  0021, ADR 0022, ADR 0024, ADR 0026, ADR 0028, ADR 0029, ADR 0031, ADR 0038

## Context

`#[integral]` newtypes should feel like the core integer they wrap without ever producing a value outside the declared
domain, and without spreading error types or generics through the API. This ADR fixes the inherent items every integral
(and float) wrapper has, its conversions, and the defaults that decide which of them exist. Operators and their forms
are ADR 0020 and ADR 0021; same-type trait impls are ADR 0019.

## Decision

### Construction and mapping

- **`try_make(raw) -> Result<Self, Raw>`** validates and returns the rejected raw value; under `error = Name` it returns
  the generated error instead (ADR 0007). It is `const` for an unvalidated type, and by `konst` otherwise (ADR 0010).
- **`make(raw) -> Self`** exists on every unvalidated wrapper and on no validated one. The primitive (even when declared
  a `Math` friend) and every primitive that casts into it safely are then `Make` friends (ADR 0024). An automatic
  integer friend exists only at the pointer widths where the cast is lossless; it needs no range test there. An explicit
  `Make` on a wider primitive still checks for narrowing. `make` calls the unvalidated `_or_panic` directly rather than
  through the friend protocol, so it stays `const`.
- **Constructors have no switches.** `try_make` and the `_or_panic` helper exist on every wrapper, and `of` and `try_of`
  (ADR 0024) on every one but a packed record's integral core (ADR 0029); no flag removes one (ADR 0022).
- **`map(f)` and `try_map(f)`** apply a closure to the raw value and validate the result once: `map` returns `Self` and
  panics on an invalid result, `try_map` returns the `Result` of `try_make`. They exist where the overlay keeps them
  (`nominal` has neither; ADR 0014). `map` has a fixed `Self` output, so the `checked` overlay leaves it out (ADR 0008);
  `try_map` stays.
- **Every operator validates its own result** (ADR 0020): `Foo(0) + 1 + 2` panics when `1` is forbidden, even if `3` is
  valid, because each `Add` call must immediately produce its declared `Output`. A chain that may pass through invalid
  values is written as `x.map(|raw| raw + 1 + 2)`, validated once.
- **An empty or full domain is an error** (ADR 0002), so no constructor needs a special return type for "no value can be
  built".

### `raw()`

- **`raw()` is always generated and always named `raw`** on every single-field wrapper. A `Copy` field comes by value,
  any other by reference:

  +-----------------------------------------------------------+-------------------------------------------------------+
  | Wrapper                                                   | `raw()`                                               |
  +===========================================================+=======================================================+
  | integral and float (bitflag value types and packed        | `const fn raw(self) -> P`                             |
  | records included)                                         |                                                       |
  +-----------------------------------------------------------+-------------------------------------------------------+
  | `&'static str` text                                       | `raw(self) -> &'static str`                           |
  +-----------------------------------------------------------+-------------------------------------------------------+
  | `String`, `Box<str>`, `Arc<str>` text                     | `raw(&self) -> &str`, `const` where the owner's       |
  |                                                           | `as_str` is                                           |
  +-----------------------------------------------------------+-------------------------------------------------------+

  An owned text lends `&str` rather than `&String`: the same type for every owner (ADR 0031), and no capacity exposed.

- **Generated code and other typekin types read the value through `Self::raw`**: packed records, `Within`, `typekin` and
  `Rescale` friends, the literal macro, and constructors in `const` contexts on stable. There is no key that renames or
  removes it, so no generated code calls a function the user can take away. Rewritten storage (ADR 0012) still returns
  the primitive.

### Conversions

- **A trait flag holds its named functions.** `into` selects `From<Self> for P` and the corresponding `into_*`;
  `try_into` selects the fallible `TryFrom<Self> for P` impls and the `try_into_*` methods, lossless or not
  (`FALLIBLE_CONVERSIONS`). The named functions are inherent in the inline expansion.
- **The impls sit on the primitive.** `From` and `TryFrom` are implemented for the target, and core's blanket impls give
  the wrapper `Into` and `TryInto`, so both `u8::from(percent)` and `percent.into()` compile. The orphan rule allows
  them for a generic wrapper too: the wrapper is local and is the trait's type parameter. A generated `From` brings
  core's `TryFrom<Error = Infallible>` for its pair, so the user cannot write a fallible one there (as with ADR 0024's
  friends); `without = into` frees the pair. There is no ingress `TryFrom<P> for Self`; `try_make` is that API.
- **One lossless cast per target.** Inline, `From<W> for P` calls the wrapper's inherent `const fn into_*`. With
  `with = external`, `From<W> for P` does the cast instead. The same per-width selection supplies `Typekin::Conversions`, a
  single descriptor for all lossless targets (ADR 0038). For example, `IntoU64: Typekin + Into<u64>` supplies `into_u64`
  by calling `Into::<u64>::into(self)`, which core forwards to `u64::from`. A user-written conversion alone does not opt
  into the name. This selection is independent of `try_into`: `limit` keeps its lossless methods and bitflag values get
  no float targets.
- **Lossless conversions read the domain.** A primitive target gets `into_*`, `From` and the lossless `try_into_*` at
  each pointer width (ADR 0003) where it holds every value the wrapper can hold: the raw type's range, or, with a
  private value field, the bounds of the API domain's `Within` form (`Maker::held`; ADR 0026; `refine` does not narrow
  them, ADR 0006; callbacks only reject more). `domain = 0..=9` on `u128` converts into `u8`, `i8` and `f32`. A visible
  field, or a domain without a form, keeps the raw type's conversions.
- **The other targets are fallible**: `try_into_*` and `TryFrom`, with `Error = ()` (ADR 0007), their bodies in
  `cast.rs` (round trip, sign, `2^bits` bounds per pointer width), shared with the facet crate's `TryIntoPrim` (ADR 0038).
  Float↔integer exactness is ADR 0004.
- `From<Self> for u8` makes core's blanket `TryFrom` and `TryInto` apply, so overlays without fallible conversions
  (`limit`, ADR 0014) still have them for their lossless targets.
- **`FromStr`** (flag `from_str`) parses the primitive and validates through `Maker::construction` (ADR 0020), the one
  path every constructor builds through, rather than calling the public `try_make` (ADR 0022). `Err` is `()`, or the
  zero-sized `{Type}ParseError` under `error = Name` (ADR 0007).

### `core` forwards

- **The integer groups** mirror the stable inherent methods of core integers, one flag and one table each (ADR 0022),
  signed-only and unsigned-only methods by repr:
  - `core_bits` (on by default; `CORE_BITS`): the bit counts and `leading_*`/`trailing_*`, `is_power_of_two`, `ilog*`,
    `isqrt`, `bit_width`, `highest_one`/`lowest_one`/`isolate_*`, `reverse_bits`, `rotate_*`, `swap_bytes`, the funnel
    and unbounded shifts, their checked forms, and `BITS`;
  - `core_bytes` (on by default; `CORE_BYTES`): `to_be_bytes`/`to_le_bytes`/`to_ne_bytes`, their `from_*` constructors,
    `to_be`/`to_le`/`from_be`/`from_le`;
  - `core_math` (on by default; `CORE_MATH`): `abs`, `abs_diff`, `unsigned_abs`, `signum`, `is_positive`/`is_negative`,
    `pow`, `div_euclid`/`rem_euclid`, `div_ceil`, `midpoint`, `next_multiple_of`, `is_multiple_of`, `next_power_of_two`,
    `cast_signed`/`cast_unsigned`, their checked forms, `carrying_*`, and `borrowing_sub`;
  - `core_wrapping`, `core_saturating`, `core_overflowing`, `core_strict` (opt-in): the `wrapping_*`, `saturating_*`,
    `overflowing_*`, and `strict_*` methods.

  The restricted overlays turn every group off (ADR 0014). Methods returning `Self` validate: they panic on an invalid
  result, and their checked forms return `None` (ADR 0021); the operators' own checked forms (`checked_add`, …) belong
  to the operators and `checked_all`, not to a group. A forward is `const` only where core's method is stable `const`,
  "matching core's stability exactly"; `funnel_shl`/`funnel_shr`, newer than `rust-version`, exist only under
  `with = nightly`.

- **`unsafe` core methods are never forwarded** ("Do not replicate or implement 'unsafe' stuff from core"), even where
  typekin uses them internally under `unsafe_code = allow` (ADR 0011). A test asserts `unchecked_add` is absent
  (`assert_no_method!`).

- **`core_ascii`** (opt-in, `u8` only; an error on any other type) forwards `u8`'s stable `is_ascii*` queries,
  `eq_ignore_ascii_case`, `to_ascii_uppercase`/`to_ascii_lowercase` (validated, like every `Self` result) and
  `escape_ascii` from the `CORE_ASCII` rows. Off by default because most `u8` wrappers are not characters.
  `make_ascii_*` (`&mut self`) is not forwarded: `x = x.to_ascii_uppercase()` validates.

- **Bit-part accessors** (flag `bit_access`; unsigned reprs only): the parts `byte{i}`, `word{i}`, `dword{i}`,
  `qword{i}`, numbered least-significant first, endian-independent, each behind the pointer widths that have it for
  `usize`. A part as wide as the repr (`byte0` on `u8`) is kept. Like `raw()`, these stay inherent `const fn`s on stable
  even with `with = external`, without a prelude import. The block is emitted only when it has a part:

  ``` rust
  let it = My32::make(0xa1_b2_c3_d4);
  assert_eq!(it.word0(), 0xc3d4);
  assert_eq!(it.byte3(), 0xa1);
  ```

### `Neg`

- Signed integers and floats get `Neg` by default, except where the overlay removes it (`point`, `counter`, `limit`,
  `nominal`; ADR 0014); integer `Neg` follows the overlay's arithmetic (primitive, wrapping, or checked). Unsigned
  integers have none, whatever the overlay. Bitflag value types have none whatever their sign: the complement of a set
  of flags is `Not` (ADR 0028). When `Neg` (and `abs`) skip validation is ADR 0005.

### `Default`

- An integral or float item's own `#[derive(Default)]` is consumed (`zz_lib::take_derive`, `settle_default`): typekin
  generates `Default` from the primitive's default (`0`, `+0.0`) without a runtime check and without bounds on generic
  parameters. It is allowed when the domain admits zero at every pointer width and there are no callbacks, and an error
  at `Default` otherwise.
- With callbacks, the opt-in `with = default_or_panic` (instead of the derive) validates zero at run time and panics on
  rejection. Beside the derive, without callbacks, with a domain rejecting zero, or under the `checked` overlay it is an
  error. A bitflag value type takes the flag through its nested `integral = [..]`.
- Neither family gets a zero constant. The generated `Default` is a `const impl` under `konst = nightly` (ADR 0010).

## Rejected alternatives

- **Validate only the final value of a chain.** Impossible with a per-call `Output`. An accumulator/builder type was
  offered and not built; `map`/`try_map` cover the need.
- **Names `map_raw`/`try_map_raw`.** Renamed to `map`/`try_map` by the user; no reason recorded.
- **Fallible operators by default, or no operators so that callers cast raw values by hand.** "It will be an unpleasant
  API." Panic and fallibility are separate contracts (PHILOSOPHY.md); a type that must not panic takes the `checked`
  overlay (ADR 0008), and every type has `checked_*` (ADR 0021).
- **A generic error parameter.** "Adds generics to the API, making everything more painful": it would spread parameters
  and bounds through construction, friendship, operations and const code. "An associated type would've been ok, but
  since structs cannot currently have one, it's a no go." `error = Name` generates a concrete type instead (ADR 0007).
- **`!` as the return type for an empty domain.** `From::from` cannot return `!`, `Result<!, ()>` is unstable, and a
  bare `!` breaks `.unwrap()` callers.
- **Signed bit-part accessors (two's-complement fragments, unsigned results).** Explored, not taken: "callers may
  mistake two's-complement fragments for numeric decomposition".
- **Forwarding `unsafe` core methods.** Excluded by the user (above).
- **A removable or renamable `raw()`** (`without = fn_conv_raw`, `get_raw = PATH`). Implemented first and removed:
  generated code may not call a function the user can take away, so the raw read needed a second, hidden accessor beside
  it (ADR 0026), and a renamed accessor had to be tracked by everything that read the value.
- **Per-family names for the raw read.** One name on every wrapper is what other typekin types and generated code can
  call without knowing the family.
- **A switch per constructor or conversion function** (`fn_make`, `fn_try_make`, `fn_or_panic`, `fn_conv_of`,
  `fn_conv_into`, `fn_conv_try_into_lossless`, `fn_conv_try_into_lossy`). Implemented first and removed with every
  single-item switch (ADR 0022): `without = fn_conv_into` broke typekin's own `Into` impls unless written beside
  `without = into`, a custom `_or_panic` gave up `NonZero` storage, closure proofs, enum storage and `prove`, and
  turning `try_make` off took the literal macro and the `Within` table check with it.
- **A restricted `raw` (`raw = pub(crate) | … | None`).** A crate-private `raw` serves same-crate consumers only, a
  consumer cannot see the setting to report it (rustc's privacy error instead), and every other way the value leaves the
  type (`core_*` forwards, conversions, formatting, Serde, the facet crate's `Typekin::raw`) would need the same
  restriction. Hiding the number is not what a wrapper is for.
- **One `core_int` flag for every integer forward** (on by default). Replaced by the groups (2026-12-12): one flag put
  all 107 rows on every default integer, 43 of them `wrapping_*`, `saturating_*`, `overflowing_*`, and `strict_*` forms
  a validated type rarely wants; the cheap groups stay on, those four are opt-in.
- **The halves `lo{N}`/`hi{N}`** beside the parts. Removed (2026-12-12): each named a part again (`lo16` is `word0`).
- **`Into<P> for Self` and `TryInto<P> for Self`.** Replaced (2026-12-12) by `From` and `TryFrom` on the primitive:
  `Into` gives no `From`, so `u8::from(percent)` and `u8::try_from(percent)` did not compile.
- **Reading the value through `From`/`Into`** (`From<Self> for P`, made mandatory). `From` and `Into` stay the user's
  (the `into` flag), and:
  - the consumer does not know the source's raw type, only the tokens it wrote (`Percent`, not `u8`), and a wrapper
    implements `Into` for every lossless target (`u16`, `u32`, …), so `Into<_>` is ambiguous. Inference can be anchored
    on a published constant of the raw type (`fn read<S: Into<R>, R>(s: S, _: R) -> R`), a workaround for what `raw()`
    states directly;
  - packed `make` and `with_*`, a `Within` friend's `of`, and the literal macro's constants read the value in `const`
    contexts on stable. A trait method is `const`-callable only on nightly (`const_trait_impl`, `const_convert`); an
    inherent `const fn` is the only stable way;
  - for a text, `Into` consumes the owner, while `raw()` lends `&str`.
- **The facet crate's `Typekin::raw`** (`<Src as Typekin>::raw(x)`). It exists only under `with = external`, and the facet crate is
  never a required dependency (ADR 0038), so proofs cannot rely on it; it is also a trait method, `const`-callable only
  on nightly.
- **Accepting an empty domain with the normal return types** (every construction rejected at run time). Implemented
  first and replaced by the expansion-time error of ADR 0002: a type no value can inhabit is a configuration mistake.

## Consequences

- Chains with a forbidden intermediate panic even when the final value is valid; use `map`/`try_map`.
- With `with = external`, import `typekin::facet::prelude::*` (or the target trait) for `x.into_u64()` and its siblings.
  `u64::from(x)` and `x.into()` need no facet import. The named lossless conversions are no longer `const` on stable
  in this mode; use `konst = nightly` with `facet_nightly` for constant calls. `raw()` and bit-part access are unaffected.
- Validation costs a check on every operator, in every build (ADR 0009); README "The Catch" shows a validator that
  compiles to a no-op outside debug builds where the invariant is a development-time diagnostic.
- Every wrapper exposes its value; there is no opaque wrapper. A type that must not reveal its number is not a typekin
  wrapper over that number. A user item named `raw` on a typekin type collides with the generated one.
- New `#[must_use]` attributes on forwards (ADR 0019) can raise `unused_must_use` in user code; that is intended.
- A `u8` wrapper that is a character opts into `core_ascii`; every other `u8` wrapper keeps an API without ASCII
  methods.
