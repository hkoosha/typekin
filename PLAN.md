# PLAN_3: `typekin-rt`, the shared runtime (`with = rt`)

ADR 0051 holds the decisions; this file holds the work left. Phase 1 is done:
the workspace (`typekin`, `typekin-macros`, `typekin-rt`), the `rt` flag and
`rt_path` key, `konst_rt`, the base traits `Typekin` and `Construct`,
`Messages`, the generator (`zz_rt_gen.rs`, `just rt-gen`, staleness test
`t_rt_gen`), and the base impls for integral and float wrappers.

## Rules for every phase

- **Trait per flag group.** Each group trait is rendered by `zz_rt_gen.rs` into
  `zz_gen_stable.rs` and `zz_gen_nightly.rs` (`const trait` there), never
  written by hand, with one staleness test per generated file.
- **Emission.** Where `Cfg::rt()` is `Some`, the emitter of a moved group emits
  `impl {rt}::Group for T { … }` instead of its inherent items. The impl
  overrides only what depends on the domain: proven rows through `_proven`,
  decided float queries as constants. `const impl` by `konst_rt`.
- **Panics.** Default methods panic with `option.expect(Self::MESSAGES.kind)`. A
  new kind is a `RUNTIME_FAILURES` row, never a literal in the runtime.
- **Removals.** Under `rt`, `without = fn_X` of a function a runtime trait
  provides is an error at the removal, naming the trait. Removals of functions
  that stay generated keep working.
- **Attributes.** `#[inline(always)]` on every default method; `#[track_caller]`
  and `#[must_use]` by `zz_lib::FnAttrs`, as inline.
- **Prelude.** Every new trait joins `typekin::rt::prelude`.
- **No `unsafe` in `typekin-rt`.** Proof shortcuts stay in generated code.
- **Tests per phase.**
  - `src/e2e/test_rt_<family>.rs` with `fx_rt_<family>.rs`: each moved item
    behaves as its inline counterpart, one named test per behavior.
  - `src/unit/t_rt.rs`: the phase's diagnostics.
  - The stable `no_std` fixture case grows to cover the phase.
  - An assembly case (`asm_case_rt_<family>.rs`) where the phase moves code that
    claims erasure.
- **Expansions.** List the `_exp.rs` files a phase makes stale; regenerate only
  once development is done.

## Phase 1 leftovers

- [ ] `examples/my_rt_exp.rs` is a placeholder: `just rt-expand` once
      development is done.

## Phase 2: the primitive layer (done)

`typekin::rt::num`, generated from the forward tables by `src/zz_rt_gen_num.rs`
into `zz_gen_num_stable.rs` and `zz_gen_num_nightly.rs`.

- [x] `Int` for every integer: the `Sign::Any` rows of `CORE_INT`, core's
      checked operators (`checked_add` … `checked_neg`), and `BITS`, `MIN`,
      `MAX`, `ZERO`, `ONE`.
- [x] `SignedInt: Int` and `UnsignedInt: Int` for the sign-gated rows;
      `Gate::NightlyKonst` rows (`funnel_shl`, `funnel_shr`) only in the nightly
      module. Every forward is the same at every pointer width, so no row needs
      a `cfg`.
- [x] `Float` for `f32` and `f64` from `CORE_FLOAT`, with `CORE_FLOAT_CONSTS`
      (moved to `zz_forward.rs`).
- [x] `Ascii` for `u8` from `CORE_ASCII`.
- [x] `TryIntoPrim`: every primitive as every other, bodies from `zz_cast.rs`,
      which the integral wrappers' `try_into_*` now use too (their expansions
      are unchanged).
- [x] Constness: rows whose function is not `const` get their own non-const
      trait (`UnsignedIntNonConst`, `FloatNonConst`, `AsciiNonConst`); a unit
      test checks that every row has exactly one trait per module.
- [x] Forwards call `(&self).name(..)`, so method lookup finds the primitive's
      own function whether it takes `self` or `&self`.
- [x] Tests: staleness per generated file, `test_rt_num`, a stable `no_std`
      case, and a nightly case using the `const impl`s.
- `FLOAT_MATH` moved to phase 6: its provider (`std` inherent methods or
  `::core::fNN::math`) is the float wrapper's choice, decided there.

## Phase 3: `nominal`, `version`, `limit` (done)

- [x] Marker traits with blanket impls: `Nominal: Typekin + Copy + Eq + Hash +
      Debug` and `Limit: Nominal + Ord + TryMap + FromStr`. No `Version`
      marker: a version is `Nominal + Ord`, and its own API (`is_supported`,
      `require_supported`, `{Type}Unsupported`, `CURRENT`, `SUPPORTED`) stays
      generated.
- [x] `TryMap` and `Map` (flag `map`): default methods `try_map` and `map`,
      `map` panicking through `rt::fail(Self::MESSAGES.map)`. `Map` only where
      `map` exists (not below `panic_at = anything`) and validates in every
      build: under `enforcement = lax`, `map` stays inline, since the runtime
      cannot build an unvalidated value. In the nightly module both take `const`
      closures, as `konst_map`'s inline `map` does.
- [x] `FromStr` forwards to `rt::parse::<Self>`; its error stays generated.
- [x] Constness: the runtime's impls are `const` by `konst_rt`; an explicit
      `konst_*` of a group the runtime provides (`RUNTIME_KONSTS`: `konst_map`)
      that disagrees is an error at the flag.
- [x] `rt::fail(message) -> !`: the one way runtime code panics
      (`Option::expect`).
- [x] The prelude (`Construct`, `Map`, `TryMap`, `Typekin`) is generated with
      the traits.
- [x] Tests: `test_rt_profiles` (markers, `map`, `try_map`, `lax`, `panic_at`,
      `FromStr`, no inherent `map` under `rt`), unit tests for the constness
      error, and a nightly case using `map` and `try_map` in constants.
- Not done, on purpose: `Debug`, `Hash`, `Display`, and radix formatting keep
  their one-line bodies; a runtime helper would add a call and save nothing.
- `limit` has no fallible conversions (`FALLIBLE_CONVERSIONS`), so the
  conversions move with `int` in phase 4, and so does the removal diagnostic:
  phase 3 moves no function a removal can name.

## Phase 4: the `int` profiles and `counter` (done)

- [x] Wrapper traits over the primitive layer, one per row trait (`ROW_TRAITS`,
      `zz_rt_rows.rs`): `CoreInt`, `SignedCoreInt`, `UnsignedCoreInt`,
      `UnsignedCoreIntNonConst`, `CoreAscii`, `CoreAsciiNonConst`, with every
      generated checked form. Deviation: no
      `CoreIntRaw`/`CoreIntWrap`/`CoreIntChecked` split; below
      `panic_at = anything`, and under `strict` or `lax`, the forwards stay
      inline, since the default bodies are the `invariant`, `anything` ones.
- [x] Closed rows override their default (method and checked form) with the
      inline body.
- [x] `CoreAscii` (`u8`, opt-in) and `TryIntoPrim` (overridden where the domain
      makes a target lossless). Deviation: `BitAccess` stays generated (its
      method set depends on the width).
- [x] `Counter` with the `overflow` message row; `successor_closed` counters
      override all three methods. `FIRST` stays generated.
- [x] Deviation: `precedes` stays generated (one comparison); no `Serial`.
- [x] The removal diagnostic, with unit tests. `RUNTIME_KONSTS` gains
      `konst_core_int` and `konst_try_into`. Deviation: not `konst_value`, which
      governs functions that stay inline; `Counter` is as `const` as `konst_rt`.
- [x] Stays generated: operators and `{Op}Rhs`, assignments, `Neg`/`Not` impls,
      friend protocols, `Step`, `Sum`/`Product`, `make_clamped`,
      `from_f64_clamped`, `MIN`/`MAX`/`DOMAIN`, `BITS`, `into_*`.
- [x] Assembly case `asm_case_rt_int.rs`: a validated row, a checked form, a raw
      row, a proven override, `next`, and a conversion match the raw code at
      opt-levels 1, 2, 3, s, z and differ at 0.

## Gate: measure before going on (done: passes)

- [x] `arena/rt_bench/bench.py`: N wrappers over 13 shapes (domains and
      profiles), built without and with `with = rt`.
- [x] `cargo check` and `cargo build --release` wall time, the stripped binary
      and its `.text`, and the expansion, at N = 50 and N = 200.
- [x] The numbers are in ADR 0051: `check` 26 to 28% and release builds 25%
      faster, expansion 31 to 32% smaller, binaries identical.

## Phase 5: `Within` and `Rescale` engines (done)

- [x] `zz_domain_within_const.rs` and `integral_rescale_const.rs` rendered into
      the runtime as `rt::within` and `rt::rescale` (`zz_rt_engines.rs` owns the
      names, `zz_rt_gen_engines.rs` renders `zz_gen_engines.rs`), stable
      `const fn`s; typekin keeps compiling the same files.
- [x] Under `rt`, the generated scope imports the runtime's items under the
      emitted names instead of the verbatim copies.
- [x] Published `__TYPEKIN_WITHIN_V1_*` keep their format. Tests: inline and
      `rt` sources with `rt` and inline targets, primitives, a generic `rt`
      target (e2e), the rejections with `rt` targets and the generic `rt` target
      where instantiated (fixtures `check` and `compile`) with its negative
      control, and a stable `no_std` case.

## Phase 6: `float` (done)

- [x] `CoreFloat` (constants as associated constants, usable in `const` on
      stable; predicates; `Self` rows with `MESSAGES.result`; every checked
      form), `CoreFloatNonConst`, and `CoreFloatUnordered` (`min`, `max`,
      `clamp`, only without `Ord`). `CoreInt` gains `BITS` the same way.
- [x] Decided queries override their defaults.
- [x] `FloatMath`, `FloatMathNonConst`, `FloatMathStd` from `FLOAT_MATH`: the
      nightly module through `::core::fNN::math`, the stable one and the `std`
      rows through `std` (the runtime's `std` feature, `rt_std`); a row trait's
      `Gate` and `Provider` decide (`zz_rt_rows.rs`).
- [x] Deviation: NaN-free `Eq`, `Ord`, `Hash` stay generated (a comparison or
      two each).
- [x] `point` floats implement only what `POINT_OFF` leaves (its flags).
- [x] Float conversions through `TryIntoPrim`; tests in `test_rt_float.rs`,
      fixtures (stable `no_std`, nightly `const` with `math = nightly`), and
      float probes in `asm_case_rt_int.rs`.

## Phase 7: `text` (done)

- [x] The runtime's `alloc` feature (`rt_alloc` on `typekin`; `std` implies it);
      `Raw = String`, the same type under `std = false`.
- [x] `rt` flag in `TextFlag`, `rt_path` at `Site::Text`, `konst_rt` taken by
      the text family (`KonstRow::text()`); `konst_text_access` joins
      `RUNTIME_KONSTS`.
- [x] `Text`: required `as_string`; defaults `as_str`, `as_bytes`, `len`,
      `is_empty`, `capacity`, `into_bytes`.
- [x] `TextEdit`: the consuming checked edits (`try_push` … `try_retain`,
      `try_remove`, `try_pop`) through `try_construct`; `STRICT` (associated
      constant, `true` under `strict`) gates the prechecks, which panic with
      `MESSAGES.text_index` (new row).
- [x] One method table for inline and runtime (`zz_methods_text.rs`).
- [x] Stays generated: `is_valid`, the constraint scan, `map`, `parsed()`,
      friends, published constants, `Default`/`EMPTY`, `Add<&str>` (deviation:
      its body stays inline, no `text_add` row).
- [x] Tests in `test_rt_text.rs`, diagnostics in `unit/t_rt.rs`, fixtures
      (`no_std` with `alloc`, nightly `const` reads).

## Phase 8: `duration` and `bytes` (done)

- [x] `duration`: flag and key; `UnitDuration` with required `CountError`,
      `count`, and `try_from_count`, defaults for `checked_add` … `checked_div`
      (`zz_methods_duration.rs`, shared with the inline forms). Deviation: the
      operators keep their inline bodies (a call each).
- [x] `bytes`: flag and key; `HexBytes<const N: usize>` with `Raw = [u8; N]`,
      `type Text` (`[u8; 2N]`), `BLANK`, `UPPER`, and `encode`/`decode` defaults
      over `rt::hex` (codec bodies in `zz_hex_bytes.rs`, shared with the inline
      helpers); `Debug`, `Display`, `FromStr`, and Serde call them. Deviation:
      the codec is not `const`, as the inline one is not.
- [x] Tests in `test_rt_duration.rs` and `test_rt_bytes.rs`, diagnostics in
      `unit/t_rt.rs`, fixtures (stable `no_std`, nightly `const` duration).

## Phase 9: `bitflag` (done)

- [x] The root's `with = rt` and `rt_path` forward to the value type; the
      `integral = [..]` rejection now points to the root (unit tests updated).
- [x] `FlagEnum` for the enum: required `items`, `name`, `from_name`, `raw`;
      `type Value`; value builders as defaults. `FlagEnumNonConst`: iterators.
- [x] `FlagSet` for the value type: `type Flag`, `const ALL`; defaults for the
      set algebra, known and unknown bits, `into_flag`. `FlagSetNonConst`:
      iterators and `contains`.
- [x] The three iterators as generic runtime structs; the text grammar as
      `rt::flags::format` and `parse` (`Rejection`); one table for inline and
      runtime (`zz_methods_bitflag.rs`).
- [x] Stays generated: the variant constants, `name`/`items`/`from_name` bodies,
      the root friend protocol, the literal macro.
- [x] Deviation: the value type takes the enum's visibility under `rt`.
- [x] Tests in `test_rt_bitflag.rs`, diagnostics in `unit/t_rt.rs`, fixtures
      (stable `no_std`, nightly `const`).

## Phase 10: `packed` (done)

- [x] Flag and key at `Site::Packed`; the base impl (`Raw` = the `repr`,
      `try_construct` = `try_make`) through the integral core (`Cfg::embed_rt`,
      shared with bitflag).
- [x] Everything packed-specific stays generated (fields, `make(values)`,
      `with_*`, fit proofs).
- [x] Tests in `test_rt_packed.rs`; diagnostic in `unit/t_packed.rs`.

## Phase 11: Serde helpers (done)

- [x] The runtime's `serde` feature (`rt_serde`); helpers for raw serialization,
      validated deserialization with `MESSAGES.value`, and the bitflag, text
      (writing), duration, and bytes forms (`rt::serde`); `Messages` gains
      `syntax` and `hex_digit`.
- [x] Generated Serde impls forward to them; the consumer still supplies
      `serde`, unified with the runtime's by Cargo.
- [x] Deviation: a text's `Deserialize` and a duration's `{type}_serde` module
      stay generated.
- [x] Tests in `test_rt_serde.rs`; stable `no_std` fixture with `rt_serde`.

## Phase 12: wrap-up (done)

- [x] Examples: `my_rt` covers every family. Deviation: no per-family `rt`
      examples; each family's `rt` surface is the inline one moved behind
      traits, which one example and the `test_rt_*` modules show.
- [x] Assembly cases `rt_int` and `rt_kinds` (bitflag set algebra and checks,
      duration arithmetic) on the host at every opt-level and on AArch64 at 3
      and z. Bytes has none: its codec is `#[inline]`, not `#[inline(always)]`.
- [x] Fixtures: wasm32 with `rt_nightly`; `konst = nightly` with `rt_nightly`
      for every family (`LITERAL`); Miri over enum, `NonZero`, counter, and
      bitflag-value storage through the runtime (`miri_rt_sound`).
- [x] `PHILOSOPHY.md`: the self-sufficient default and the opt-in runtime.
- [x] Found and fixed: a private bitflag enum's `rt` value type was declared
      unreachable; `FlagSetNonConst` and `FlagEnumNonConst` needed where clauses
      rustc does not imply, so they were unusable as bounds alone.
- [ ] Regenerate the stale expansions once the user confirms.

## Open questions (decided)

- Profile marker traits keep the profile's name (`Nominal`, `Limit`, …): the
  group traits are named after capabilities (`CoreInt`, `Counter`), so nothing
  clashes and a bound reads as the declaration does.
- Lossless `into_*` stay inherent and generated: their set follows the domain
  per pointer width, so an `IntoPrim<P>` would need per-type, per-width marker
  impls and would add nothing a caller cannot write with `Into`.
- Every `rt` type has every `checked_*` twin (ADR 0051, phase 4): a generic
  caller needs the whole family, and a twin that cannot fail costs nothing.
