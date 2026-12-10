# ADR 0051: `typekin-rt`, shared runtime traits (`with = rt`)

- Status: Accepted; implemented (phases 1 to 12); `enforcement` parts superseded by ADR 0071
- Date: 2026-11-30
- Related: the workspace (`typekin/`, `typekin-macros/`, `typekin-rt/`), `src/rt/base.rs` (`Rt`, `RUNTIME_FAILURES`,
  `BaseParts`), `src/rt/render/traits.rs`, `src/rt/render/num.rs` (`PRIM_TRAITS`), `src/integral/cast.rs`,
  `src/ztests/unit/t_rt_gen.rs`, `src/integral/impls.rs` (`make_rt`), `src/integral/items.rs` (`try_make_body`,
  `make_body`), `src/integral/cfg.rs` (`IntegralFlag::Rt`, `WrapperWide::rt_path`), `src/zz_lib.rs` (`Key::RtPath`,
  `Konsts::Rt`); ADR 0033, ADR 0035

## Context

Generated types are self-sufficient: an expansion needs no crate but `core` (and `alloc` or `std` for text). The price
is paid per type. `my_nominal` declares three types in 34 lines and expands to 579; `my_flag` expands to 3529. Most of
that code depends only on the raw type: the `core` forwards, the conversions, the bitflag set algebra and text grammar,
the `Within` and `Rescale` proof engines. Every type compiles its own copy.

## Decision

### Crates

The repository is a workspace. `typekin` is the crate users depend on: it re-exports every macro of the proc-macro crate
`typekin-macros` and, with its `rt` feature, the runtime crate `typekin-rt` as `typekin::rt`. A proc-macro crate can
export nothing but macros, so the path `::typekin::rt` needs the facade. The default expansion stays self-sufficient;
the runtime is opt-in, and providing it (the feature) is the user's part.

### Opting in

- `with = rt` (flag `rt`, off by default) implements the runtime traits at `::typekin::rt`. `rt_path = PATH` names
  another path that provides the same items, re-anchored under `hide_in` like every configuration path. Both are
  wrapper-wide: a facet rejects them, and bitflag takes them on its root, which forwards them to the value type
  (`integral = [..]` rejects them). `rt_path` without `with = rt` is an error at the key.
- Families gain the flag phase by phase (below); a family without it reports `rt` as an unknown flag.

### Base traits

```rust
pub trait Typekin: Sized {
    type Raw;
    type Error;
    const MESSAGES: Messages;
    fn try_construct(raw: Self::Raw) -> Result<Self, Self::Error>;
    fn raw(self) -> Self::Raw;
}

pub trait Construct: Typekin {
    fn construct(raw: Self::Raw) -> Self;
}
```

- `try_construct` validates as `try_make` does and fails with its error; `raw` reads the raw value. Generated impls
  write both bodies from the storage, never by calling the public functions (which a removal may drop).
- `Construct` exists only where `make` does: a validated type has no public panicking constructor, and the runtime does
  not add one.
- `make`, `of`, `try_make`, and `raw` stay inherent `const fn`s.
- Nothing is `#[doc(hidden)]` or named to look internal: whatever the runtime needs from a type is a public, documented
  requirement that a hand-written impl supplies as well.

### Messages (amends ADR 0035)

- `MESSAGES` holds one `&'static str` per failure kind the runtime panics with (`RUNTIME_FAILURES`), the same literals
  `Messages::panic` builds.
- Runtime code panics with `option.expect(Self::MESSAGES.kind)`, written once as `rt::fail(message) -> !`. It prints the
  static part alone; core formats the `&str` once, in its cold `expect_failed`. The call site passes a pointer, a
  length, and a location to one call, as `panic!("literal")` does (x86-64, `-O`): no `Display` argument stays in it,
  which is what ADR 0035's rule against `panic!("{}", ..)` protects. `Option::expect` is `const` on stable and keeps
  `#[track_caller]`.
- Code typekin emits into the consumer's crate keeps `panic!("literal")`. `panic!("{}", ..)`, `Result::expect`, and
  `unwrap` stay rejected: the first keeps the `Display` call, the others carry the value.

### Trait groups

- One runtime trait per flag group (`CoreInt`, `CoreAscii`, `TryIntoPrim`, `Map`, `Counter`, `CoreFloat`, `FloatMath`,
  `Text`, `TextEdit`, `UnitDuration`, `HexBytes<N>`, `FlagEnum`, `FlagSet`), each a supertrait chain over `Typekin`.
  Profiles are marker traits with blanket impls (`Nominal: Typekin + Copy + Eq + Hash + Debug`,
  `Limit: Nominal + Ord + TryMap + FromStr`), so a richer profile's wrapper is also a poorer one. A version is
  `Nominal + Ord`; its own API stays generated.
- Methods move from inherent to trait: callers bring them into scope with `use typekin::rt::prelude::*`.
- A domain-dependent body overrides the default in the generated impl: a proven row constructs through `_proven`, a
  decided float query returns its constant.
- What the runtime cannot do stays inline: it builds only through `try_construct`, so `enforcement = lax`, whose
  panicking checks run only with debug assertions, keeps those functions generated (`map`).
- Stays generated: operators and the `{Op}Rhs` dispatch (a runtime `impl<T> AddRhs<W> for T` breaks the orphan rule),
  friend protocols (their privacy is the capability boundary), the lossless `into_*` (their set follows the domain),
  validation, storage, proofs and the published `Within` and text constants, `FIRST`/`MIN`/`MAX`/`DOMAIN`, the literal
  macro, and the error types. `core` trait impls stay per type (orphan rule); a body longer than a call forwards to a
  runtime helper (`FromStr` to `rt::parse`), a one-line body (`Debug`, `Hash`, formatting) stays as it is.
- Under `rt`, `without = fn_X` of a function the runtime provides is an error: a trait impl brings all its methods.
  (Superseded by ADR 0065: there are no per-function removals.)

### Integer wrappers (phase 4)

- Each row trait of the primitive layer that a family forwards has a wrapper trait over `Typekin<Raw: num::X>`:
  `CoreInt`, `SignedCoreInt`, `UnsignedCoreInt`, `UnsignedCoreIntNonConst`, `CoreAscii`, `CoreAsciiNonConst`
  (`ROW_TRAITS` in `rt/rows.rs` names them beside the primitive traits). A default method binds each wrapped argument's
  raw value, calls the primitive trait, and validates every `Self` in the result through `try_construct`, failing with
  `MESSAGES.result`; a row with a generated checked form gets `checked_{name}` beside it, `None` where the primitive
  function would panic (`is_zero`, `BITS`) or the result is invalid. Every rt type has every checked form, where an
  inline type has them only where they can fail.
- `TryIntoPrim` (the wrapper trait) converts the raw value with `num::TryIntoPrim`; a wrapper overrides a target, at the
  pointer widths where its domain makes it lossless and the raw type does not, with the plain cast. `TryInto` impls call
  it, and are as `const` as its impl (`konst_try_into` is in `RUNTIME_KONSTS`). The lossless `into_*` stay generated.
- `Counter` holds `next`, `saturating_next`, and `checked_next`: `checked_add(1)` (`MESSAGES.overflow`, a new
  `RUNTIME_FAILURES` row) and `try_construct`. A counter whose domain runs to the raw type's maximum overrides all three
  with its inline bodies.
- A closed row (a closure proof, or a structural one) overrides its method and its checked form with the inline body,
  which skips validation.
- The forwards and `Counter` move only where their default bodies are the inline ones: an integer under
  `enforcement = invariant` and `panic_at = anything`. `strict` prechecks with its own messages, `lax` checks only in
  debug builds, and below `anything` a failure is a result, so those keep the inline functions (and their removals).
  Rows only the nightly module has stay inline as well.
- Stays generated as well: `BitAccess` (its methods depend on the width), `precedes` (one comparison), `BITS`.

### Proof engines (phase 5)

- `typekin::rt::within` (the `Within` subset check and its refutation messages) and `typekin::rt::rescale` (the hull of
  a published form and the linear map) are `domain/within_const.rs` and `integral/rescale_const.rs`, rendered
  (`rt/render/engines.rs` into `zz_gen_engines.rs`): stable `const fn`s, the files' item comments as docs. Typekin still
  compiles both files and emits them verbatim into inline targets, so one source serves the macros, the inline
  expansion, and the runtime.
- The runtime names only the public items (`subset`, `Verdict`, `BUDGET`, `refute`, `explain`, `map`, `hull`, `Hull`,
  `Round`, …; `rt::engines` owns the table); private helpers keep their prefixed names, which keep them apart from
  locals of the same word.
- An `rt` target imports them under the names its generated code uses
  (`use ::typekin::rt::within::{subset as __typekin_within_subset, …}`) instead of the verbatim copy, so the proofs,
  their forcing constants, and their messages are unchanged. Published `WITHIN_*` keep their format: `rt` and inline
  types are each other's sources and targets.

### Floats (phase 6)

- `CoreFloat`, `CoreFloatNonConst` (`total_cmp`), and `CoreFloatUnordered` (`min`, `max`, `clamp`, implemented only
  without `Ord`, whose methods of the same names a NaN-free wrapper has) hold `core_float`; `FloatMath`,
  `FloatMathNonConst`, and `FloatMathStd` hold `float_math`. A row trait has a gate (`Gate`) and a provider
  (`Provider`): `core`'s methods, the float math `::core::fNN::math` has (the nightly module calls it, the stable one
  `std`'s methods under the runtime's `std` feature), or `std`'s only (`std` feature, `rt_std` on `typekin`). A wrapper
  implements `FloatMathStd` only under `math = std`.
- A query the domain decides (`is_nan` of a NaN-free type) overrides its default with the constant answer, beside the
  closed rows.
- The primitive's constants are associated constants of the wrapper traits: the float constants on `CoreFloat`, `BITS`
  on `CoreInt` (`MIN` and `MAX` stay the domain's, inline).
- The conversions go through `TryIntoPrim` for floats too.
- Deviation from the plan: NaN-free `Eq`, `Ord`, and `Hash` stay generated; their bodies are a comparison or two, as
  `Debug`'s and integers' are.

### Text (phase 7)

- `Text` (runtime feature `alloc`, `rt_alloc` on `typekin`; `const trait` in the nightly module) requires
  `as_string(&self) -> &String` and has the reads `as_str`, `as_bytes`, `len`, `is_empty`, `capacity`, and `into_bytes`
  (through `Typekin::raw`). `TextEdit: Text` holds the consuming checked edits (`try_push` … `try_retain`, `try_remove`,
  `try_pop`), each rebuilt through `try_construct`, so `Raw = String` whether the type names `std`'s or `alloc`'s.
- `TextEdit::STRICT` (`false` by default, `true` under `enforcement = strict`) decides the index prechecks, which panic
  with `MESSAGES.text_index`.
- Inline and runtime methods come from one table, `text/methods.rs` (`TextSite`): the inline instance reads the field
  and calls `try_make`, the runtime's `as_string` and `try_construct`.
- Stay generated: `is_valid`, the constraint scan, `try_make`'s body (shared with `try_construct`), `map`, `parsed()`,
  friends, published constants, `Default`/`EMPTY`, `Deref`, and `Add<&str>`.
- Deviations from the plan: `as_str` is a default method, not required; `Add<&str>` keeps its inline body, so no
  `text_add` message row.

### Durations and bytes (phase 8)

- `UnitDuration` (`Typekin<Raw = Duration>`; `const trait` in the nightly module) requires `type CountError`, `count`,
  and `try_from_count`, whose impls are the inherent bodies, and has `checked_add`, `checked_sub` (`Self`),
  `checked_mul`, and `checked_div` (`u64`) as defaults: every `rt` duration has all four, an inline one only those its
  `math_*` flags opt into. The body is one owner's, `zz_methods_duration.rs`. `count`, `raw`, `try_from_count`, and
  `try_make` stay inherent `const fn`s, and the operators stay generated (their bodies call `_count_or_panic`).
- `HexBytes<N>` (`Typekin<Raw = [u8; N]>`) has `type Text`, the `[u8; 2N]` of the digits that stable Rust cannot name
  from `N`, with `BLANK` and `UPPER` (the case) as required constants, and `encode` and `decode` as defaults over
  `rt::hex`: `encode`, `decode`, `Rejection`, and `HexText`, the padded `Display`. Debug, `Display`, `FromStr`, and
  Serde call them instead of the type's private helpers; the codec's bodies are `zz_hex_bytes.rs`'s, which the inline
  helpers use as well. A bytes type without callbacks also implements `Construct` (`Error = Infallible`).
- Deviations from the plan: the codec is not `const` (the inline one is not either: it iterates `str::chars`), and
  `HexBytes` is no `const trait`; the operators of durations keep their inline bodies, which are a call.

### Bitflags (phase 9)

- The root's `with = rt` and `rt_path` are the value type's: its integral impls bring `Typekin` and the integer traits.
  A `konst_*` of a group the runtime provides follows `konst_rt` there (`check_runtime_konsts` rejects a root that says
  otherwise); `without = impl_value` beside `rt` is an error.
- `FlagEnum` (`const trait` in the nightly module) requires `type Value`, `items`, `name`, `from_name`, and `raw`, whose
  bodies are the inline enum's, and has the value builders (`into_value`, `all`, `inserted`, the `from_bits*`, `empty`,
  `all_*`) as defaults; `FlagEnumNonConst` holds `iter`, `iter_values`, and `iter_defined_names`.
- `FlagSet` (`Typekin<Raw: num::Int>`; `const trait` in the nightly module) requires `type Flag` and `const ALL` (the
  variants' union) and has the set algebra, known and unknown bits, `from_name`, and `into_flag` as defaults, building
  through `try_construct` and panicking with `MESSAGES.value`; `FlagSetNonConst` holds the iterators and `contains`. The
  primitive layer gains `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `from_hex_bits`, and `unsigned_bits`, since operator
  traits are not `const` on primitives in generic code.
- `rt::flags` holds the text grammar (`format`, `parse`, `Rejection`), which `Display`, `FromStr`, and Serde call, and
  the iterators `IterItems`, `IterFlags`, and `IterValues`.
- One table, `zz_methods_bitflag.rs`, renders the value type's inline functions and the runtime's defaults, the
  grammar's bodies, and the iterators' `next`; the operations are the primitive's operators inline and the `num::Int`
  methods in the runtime (`BitOps`).
- Stay generated: the variant constants, the enum's operators, comparisons, `Not`, `Display`, the friend protocol,
  Serde, and the literal macro.
- Deviations from the plan: under `rt` the value type is declared with the enum's visibility (re-anchored under
  `hide_in`), not `pub`, since `FlagSet::Flag` names the enum in a public impl; the iterators and `contains` are no
  `const` methods (the inline iterators are under `konst_iterator`). The non-const traits carry no where clauses, so
  each alone suffices as a generic bound.

### Packed records (phase 10)

- `with = rt` and `rt_path` on `packed` reach the record's integral core (`Cfg::embed_rt`, shared with bitflag): it
  implements `Typekin` with `Raw` = the `repr` and `try_construct` = `try_make`'s validation (unclaimed bits, then each
  wrapper field), and no `Construct`, since a record has no raw `make`. The core has no forwarded groups, so `Typekin`
  is all `rt` adds.
- Everything packed-specific stays generated: the fields' accessors, `make(values)`, `with_*`, `fields`, and the fit and
  `non_zero` proofs.

### Serde (phase 11)

- The runtime's `serde` feature (`rt_serde` on `typekin`; an optional `serde` dependency without default features, which
  Cargo unifies with the consumer's) holds `typekin::rt::serde`; a type with `with = [rt, serde]` needs it. Its impls'
  bodies are one call:
  - `serialize_raw` / `deserialize_raw`: integers, floats, packed records, and bitflag values in value form; reading
    validates through `try_construct`.
  - `serialize_count` / `deserialize_count`: durations, through `UnitDuration`.
  - `serialize_hex` / `deserialize_hex`: bytes, hex text or `N` bytes.
  - `serialize_flag`, `deserialize_flag`, `serialize_flags`, `deserialize_flags` with `FlagRepr` (`Auto`, `Name`,
    `Value`): bitflags.
  - `serialize_text` (feature `alloc`): text.
- A rejection is the static message of `MESSAGES` (`value`, and the new rows `syntax` and `hex_digit`), `: `, and what
  was read: the inline impls' text.
- Stay generated: a text's `Deserialize`, which validates the `String` before giving it to `try_construct` (whose error
  does not carry it), and a duration's `{type}_serde` module for plain `Duration` fields.

### Constness

- `konst_rt` (`Konsts::Rt`, nightly-only, so on under `konst = nightly`) emits `const impl` of the runtime traits. The
  runtime declares them `const trait` under its `nightly` feature (`rt_nightly` on `typekin`).
- Stable rejects `const trait` even in an item a `cfg` removes, so the runtime holds each trait twice, in generated
  modules `zz_gen_stable.rs` and `zz_gen_nightly.rs`, of which `cfg` loads one.
- On stable, trait methods are not `const`. Free functions of the runtime (proof engines, hex, flag text) stay
  `const fn`.
- Under `rt`, a group the runtime provides is exactly as `const` as the impls: an explicit `konst_*` of such a group
  (`RUNTIME_KONSTS`) that disagrees with `konst_rt` is an error at the flag. In the nightly module, methods taking a
  function take a `const` one (`[const] FnOnce + [const] Destruct`), as the inline functions under their `konst_*` do.

### Generated runtime code

What the runtime holds per table row (the `CORE_INT`, `CORE_FLOAT`, `FLOAT_MATH`, and `CORE_ASCII` rows,
`RUNTIME_FAILURES`) is rendered from the macros' own tables by `rt/render/traits.rs` and checked in as
`typekin-rt/src/zz_gen_*.rs`. A unit test renders them again and compares token streams (formatting and trailing commas
aside); `just rt-gen` empties and rewrites them, since the runtime must compile before the test that writes it can run.
A row added without regenerating fails the test instead of silently dropping a method from `rt` types. The prelude is
generated with the traits, so the hand-written crate root names no generated item.

### The primitive layer (`typekin::rt::num`)

- Default methods call the forwarded functions on `Self::Raw` through traits the primitives implement: `Int`,
  `SignedInt`, `UnsignedInt`, `Float`, `Ascii`, one method per forward row (`ROW_TRAITS` places each row by table, sign,
  and constness, and a unit test checks every row lands in exactly one trait), plus core's checked operators, `is_zero`,
  and the primitives' constants (`BITS`, `MIN`, `MAX`, `ZERO`, `ONE`; the float constants of `CORE_FLOAT_CONSTS`).
- A `const impl` needs every method `const`, so rows whose primitive function is not (`carrying_*`, `total_cmp`,
  `escape_ascii`) form their own traits (`UnsignedIntNonConst`, `FloatNonConst`, `AsciiNonConst`). Rows only nightly has
  (`funnel_shl`) exist only in the nightly module.
- `TryIntoPrim` converts every primitive to every other with the bodies the wrappers' `try_into_*` use: both come from
  `integral/cast.rs`.
- Forwards call `(&self).name(..)`: method lookup then finds the primitive's own function whether it takes `self` or
  `&self`, where `self.name(..)` would find the trait's own method first.
- The layer's functions are non-generic and `#[inline(always)]`: rustc compiles them only where they are used.

### Features

`typekin`: `rt`, `rt_nightly`, `rt_std`, `rt_alloc`, `rt_serde`. `typekin-rt`: `nightly` (also the float math through
`::core::fNN::math`), `alloc` (the text traits), `std` (`std`'s float methods; implies `alloc`), `serde` (the Serde
helpers).

### Interoperation

Published constants (`WITHIN_*`, `TEXT_*`) keep their format: `rt` and inline types remain each other's friends and
`Within` sources.

## Plan

| Phase | Scope |
| --- | --- |
| 1 | Key and flag, base traits, `Messages`, features, generator; base impls for integral and float |
| 2 | Primitive layer: runtime traits over the primitives, generated from the tables |
| 3 | `nominal`, `version`, `limit` |
| 4 | `int`, `sequential`, `wrapping`, `circular`, `delta`, `point`, `counter` |
| Gate | Measure `cargo check`, build time, and binary size with and without `rt` on a scaled-down crate; continue only on a real gain |
| 5 | `Within` and `Rescale` engines as runtime `const fn`s |
| 6 | `float` |
| 7 | `text` (`alloc`) |
| 8 | `duration`, `bytes` |
| 9 | `bitflag` |
| 10 | `packed` |
| 11 | Serde helpers |
| 12 | Examples, assembly cases, Miri, `no_std` |

Each phase adds `test_rt_*` e2e modules (the same behavior with and without `rt`), unit tests for its diagnostics, and
an assembly case showing the `rt` paths erase.

### Gate (measured after phase 4)

`xscript/rt_bench/bench.py` writes N wrappers cycling through 13 shapes (`int` with and without domains, `sequential`,
`wrapping`, `circular`, `delta`, `point`, `counter`) and a `main` that uses every type, twice: inline and with
`with = rt`. Times are medians of 5 rebuilds after touching `main.rs`, with typekin already built (rustc 1.102.0-nightly
2026-11-29, x86-64 Linux, 32 threads); the binary is the stripped release build.

| N   | variant | `check` s | `build --release` s | binary B | `.text` B | expansion B | expansion lines |
| --- | ------- | --------- | ------------------- | -------- | --------- | ----------- | --------------- |
| 50  | inline  | 0.67      | 0.73                | 339312   | 243427    | 2896005     | 76428           |
| 50  | rt      | 0.48      | 0.55                | 339312   | 243427    | 1981681     | 52346           |
| 200 | inline  | 2.84      | 3.09                | 343008   | 247123    | 11603871    | 305232          |
| 200 | rt      | 2.10      | 2.32                | 343008   | 247123    | 7965581     | 209390          |

- `rt` cuts `cargo check` by 26 to 28%, the release build by 25%, and the expansion by 31 to 32%; the binaries are
  identical, as the assembly cases show per function.
- `typekin-rt` itself checks in 0.09 s and builds in 0.11 s (release), once per dependency graph: its default methods
  are generic and compile only where used.
- The gain grows with what moves: phase 4 moves only the forwards, the conversions, and the counter, and `sequential`,
  `circular`, `delta`, and `point` have no `core_int`. The gate passes; phases 5 on continue.

## Consequences

- With `rt`, a type's expansion shrinks to its domain-dependent part plus trait impls; the shared code compiles once in
  `typekin-rt`.
- Trait methods are not `const` on stable and need the prelude in scope.
- Panics in runtime code go through `rt::fail`, an `Option::expect` on `None`; assembly comparisons of `rt` cases
  compare against the same.
- Profile marker traits keep the profile's name; lossless `into_*` stay generated; every `rt` type has every `checked_*`
  twin.

## Rejected alternatives

- **A hidden `#[doc(hidden)] fn __or_panic`**: the runtime's requirements are public API, not internals.
- **A required `fn panic_invalid(Failure) -> !`**: a function per type where data suffices, and not usable in `const` on
  stable.
- **`panic!("{}", msg)` in the runtime**: keeps a `Display` argument at every call site.
- **A hand-written runtime, or `macro_rules!` in it**: two copies of every table, or macros written only to cut
  repetition.
- **Generating the runtime in a build script**: the tables live in a proc-macro crate, which exports nothing else, and a
  build script adds to every user's build.
- **Traits per profile**: profiles are flag presets; root `with`/`without` moves single groups.
- **A runtime crate named `typekinrt` or `typekiner`**: the path would not match the crate's name.

## Amendment 2026-12-02: text owners (ADR 0056)

- `Text: Typekin` requires `as_str` and has `as_bytes`, `len`, and `is_empty`, without a runtime feature;
  `TextString: Text + Typekin<Raw = String>` (feature `alloc`) requires `as_string` and has `capacity` and `into_bytes`;
  `TextEdit: TextString`. Every text owner implements `Text`, a `String` text also `TextString` and `TextEdit`.
  `rt::serde::serialize_text` needs no `alloc`.
