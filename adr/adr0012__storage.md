# ADR 0012: Storage

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12)
- Related: `typekin-macros/src/integral/storage.rs` (`storage_plan`, `StoragePlan`, `Base`, `Niche`,
  `settle_enum_storage`, `settle_narrow_storage`, `narrow_enum_hull`, `settle_niche_storage`, `niche_code`,
  `settle_pattern_storage`, `owns_field`, `settle_as_ref`, `deny_storage_as_ref`), `typekin-macros/src/integral/cfg.rs`
  (`Storage`, `NonZeroPolicy`), `typekin-macros/src/integral/flags.rs` (`IntegralFlag::Nightly`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`Validation::construct_stored`), `typekin-macros/examples/my_storage.rs`,
  `typekin-macros/src/ztests/e2e/test_storage_asm.rs`, `xscript/storage_asm/compare.py`; ADR 0001, ADR 0002, ADR 0003,
  ADR 0005, ADR 0006, ADR 0007, ADR 0008, ADR 0009, ADR 0010, ADR 0011, ADR 0014, ADR 0018, ADR 0019, ADR 0028, ADR
  0029, ADR 0039, ADR 0040

## Context

An integral wrapper declares a primitive field. Its physical representation can do more than hold the primitive:

- `Option<W>` gets the size of `W` only when `W` has a niche, a bit pattern no valid `W` uses. On stable Rust a library
  can only borrow the niche of `NonZero*`, the value 0. A domain such as `..=u32::MAX - 5` excludes five values, but at
  the top, so rustc sees none of them and `Option<W>` takes 8 bytes instead of 4.
- Typekin knows the domain; rustc and LLVM do not. Closure proofs (ADR 0005) remove typekin's own checks, but not the
  checks rustc makes in every build (`/ 0`, `MIN / -1`, ADR 0009), which no safe code removes, nor bounds checks in the
  user's code. Without `unsafe`, rustc and LLVM learn a domain through two channels only: the storage type's validity
  range (`range` on parameters, `!range` on loads, surviving calls and memory), and a dominating branch inside one
  inlined body, lost at the next store or call. Typekin's knowledge reaches LLVM through the choice of storage.

Generated code should take whatever shape lets rustc and LLVM see the domain, without a second configuration system and
without changing the API.

## Decision

### One storage per wrapper, behind one path

- **Only a private field is rewritten.** `raw()` (ADR 0018), parsing, Serde, friends and constructors keep the declared
  primitive `P`. A visible field with a storage that rewrites it is an error
  (`integral storage can only rewrite a private tuple field`).

- **`StoragePlan { raw, base, unchecked, assumed, unsafe_span }`** is resolved once at the macro boundary
  (`storage_plan`). Every read of the field goes through `extract` (`extract_ref` for a borrow), every write through
  `storage_expression` or `refusable`: validated, proven, `Within`, `typekin`-friend, built-result and bitflag
  value-type construction alike. A new storage kind is a `Base` arm (ADR 0001). `unchecked` and `assumed` carry
  `unsafe_code = allow`, the default; `unsafe_span` is the annotated type's name, where the `unsafe` blocks are reported
  (ADR 0011).

  +-------------------------+-------------------------------------------------------+---------------------------------+
  | `Base`                  | Field                                                 | Chosen by                       |
  +=========================+=======================================================+=================================+
  | `Plain`                 | `P`                                                   | default                         |
  +-------------------------+-------------------------------------------------------+---------------------------------+
  | `NonZero`               | `::core::num::NonZeroP`                               | a domain without zero           |
  |                         |                                                       | (automatic)                     |
  +-------------------------+-------------------------------------------------------+---------------------------------+
  | `Enum { lo, hi, name }` | `__{Type}Storage`, `#[repr(P)]`, one variant per      | automatic for small hulls, or   |
  |                         | value of `lo..=hi`                                    | `storage = enum`                |
  +-------------------------+-------------------------------------------------------+---------------------------------+
  | `Narrow { ty,`          | the narrowest fixed-width primitive holding the hull, | `storage = narrow`              |
  | `enumerated }`          | or an enum over it, `#[repr(ty)]`, for a small hull   |                                 |
  +-------------------------+-------------------------------------------------------+---------------------------------+
  | `Niche(codes)`          | `NonZeroP` holding the value encoded per pointer      | `storage = niche`               |
  |                         | width                                                 |                                 |
  +-------------------------+-------------------------------------------------------+---------------------------------+
  | `Pattern { lo, hi }`    | `::core::pat::pattern_type!(P is lo..=hi)`            | `storage = pattern`             |
  +-------------------------+-------------------------------------------------------+---------------------------------+

- **Layout.** The wrapper's `size_of` and `align_of` equal those of the primitive the field holds, asserted in a
  generated constant (`layout_assertions`): the raw type, or narrow storage's. Enum, `NonZero`, niche and pattern
  storage, and narrow storage's enum, add niches, so `Option<W>` can shrink. These are observable layout facts and the
  crate documentation states them.

- **Packed records** build their representation through the same plan, primitive or `NonZero` (ADR 0029).

### The `storage` key

`storage = default | enum | narrow | niche | pattern`, wrapper-wide, on integral, its fixed-profile entry points, and
bitflag's nested `integral = [..]`. Floats take only `default` (`storage = enum requires an integer type`).

- **Omitted**, typekin chooses: enum storage where its default applies (below), else `NonZero` for a domain without
  zero, else the primitive. The profile plays no part: `wrapping` stores its value as `int` does.
- **`default`**: the primitive, or `NonZero` for a domain without zero; never enum storage.
- **`enum`, `narrow`, `niche`, `pattern`**: that storage, or an error at the key naming what it lacks
  (`enum storage needs a hull of at most 256 values`, `narrow storage needs a private value field`, …).

**Rewritten storage owns the field.** Enum, narrow, niche and pattern storage need a value field the wrapper owns
(`Cfg::owns_value`: private, hidden, declared by typekin; `Cfg::owns_field`). They hold no raw value to lend, so
`AsRef<raw>` is off beside them, and an explicit `with = as_ref` is an error, automatic enum storage included:

``` text
as_ref cannot borrow the raw value of enum storage; use `storage = default` to keep the primitive
```

Their hulls and encodings are the accepted domain's (`refine`, ADR 0006); `valid` callbacks are opaque to them.

### `NonZero` storage

- **Inferred from the domain.** Users declare the primitive; when the resolved domain proves zero impossible at every
  pointer width (the exact zero probe, ADR 0002; every width, ADR 0003), the field becomes `NonZeroP`. An unprovable
  domain silently keeps primitive storage.

- **`non_zero` has two user states** (`NonZeroPolicy`): unset infers; `without = non_zero` suppresses the storage only
  and leaves the domain unchanged. `with = non_zero`, at the root or in a profile, is an error
  (`` `with = non_zero` is not supported; exclude zero in the `domain` instead ``). `NonZeroPolicy::Require` is set only
  by packed's own `with = non_zero` (ADR 0029).

- **`AsRef<raw>`** exists under `unsafe_code = allow`, the default (U7, ADR 0011). Under `deny` it is off, and an
  explicit `with = as_ref` is an error:

  ``` text
  as_ref cannot borrow the raw value of NonZero storage under `unsafe_code = deny`; use `unsafe_code = allow` to
  borrow it by a pointer cast, or `without = non_zero` to store the primitive
  ```

### Enum storage

- **The default where it is free.** Without `storage`, a private validated integral is stored as an enum when its
  accepted domain's hull has at most 256 values, is the same at every pointer width (ADR 0003), and is narrower than the
  raw type (every validated `u8`/`i8` qualifies), the field is owned as above, and `unsafe_code` is `allow` (the
  default, ADR 0011). `storage = enum` asks for it also under `deny`, up to the same 256 values (`ENUM_STORAGE_MAX`).
- **Not automatic** under `unsafe_code = deny`, where the safe construction's `match` compiles to a table (Evidence).
- **The enum covers every value of the hull, holes included**; holes stay validation's job. Variants are `V{n}` and
  `M{n}` (for `-n`), the enum is `#[doc(hidden)]`, `#[repr(P)]`, named from the names table
  (`IntegralName::StorageEnum`, ADR 0001), declared beside the item (`StoragePlan::declaration`). `#[repr(u128)]`,
  `#[repr(i128)]` and `#[repr(usize)]` enums compile.
- **Writes** go through `const fn __typekin_store(raw) -> Option<Self>`: a range test and `transmute` under `allow` (U5,
  ADR 0011), a `match` under `deny`. The hull test runs on every construction path, domain-aware friends included, and
  folds where a friend's domain implies it. **Reads** are `as`. Both are valid in `const`.
- **Derives** only `Copy`, `Clone` and `PartialEq` as the wrapper's own derives need them (`const` where those are), and
  `Eq`. The wrapper's traits go through `raw()`.

### Narrow storage

`storage = narrow` stores the narrowest fixed-width primitive of the raw type's signedness that holds the hull at every
pointer width and is narrower than the raw type; `usize`/`isize` are never chosen, as a pointer-sized field would change
size per target. It needs what enum storage needs, at any hull size. It changes `size_of`, so it is never automatic.
Writes test that the value survives the narrowing (in every build under `deny`, in debug builds under `allow`) and cast;
reads cast back.

Where the hull holds at most 256 values (`ENUM_STORAGE_MAX`) under `unsafe_code = allow`, the field is an enum over the
narrow primitive instead, `#[repr(narrow)]`, with one variant per value of the hull as enum storage has
(`Base::Narrow { enumerated }`), so `Option<W>` keeps the size of `W` (`domain = ..=200` on `u32`: 1 byte, not 2).
Writes are validation or a proof, then a cast and `transmute` (U5, ADR 0011) behind a debug-build hull test; reads are
`as` and assume nothing, as the enum states the hull. Under `deny` it keeps the primitive: the safe `match` would
compile to a table, as for enum storage.

### Niche storage

`storage = niche` maps one excluded value onto 0 and stores the result in `NonZeroP`, so `Option<W>` keeps `W`'s size
for a domain that `NonZero` storage cannot serve.

- **When it applies:** the domain admits 0 at every pointer width, and excludes at least one value at every width. A
  domain without 0 has `NonZero` storage already, so `storage = niche` there is an error:

  ``` text
  niche storage needs a domain that admits 0; this one excludes 0, so `NonZero` storage already gives `Option` its
  niche; remove `storage = niche`
  ```

- **One niche value only.** Stable Rust exposes 0 and nothing else, and LLVM learns only `stored != 0`. Moving the whole
  gap buys nothing over moving one value: `Option<Option<W>>` keeps its extra word either way.

- **Typekin chooses the encoding per pointer width** (`niche_code`); it is not configurable:

  +-----------------------------+------------------------------------------------------+------------------------------+
  | Domain excludes             | Stored as (`Niche`)                                  | Comparisons (scalar probes)  |
  +=============================+======================================================+==============================+
  | unsigned `MAX`              | `!raw` (`Not`)                                       | free (order reversed)        |
  +-----------------------------+------------------------------------------------------+------------------------------+
  | signed `MIN`                | `raw ^ MIN` (`Flip`)                                 | free (signed ↔ unsigned)     |
  +-----------------------------+------------------------------------------------------+------------------------------+
  | signed `-1`                 | `!raw` (`Not`)                                       | free (order reversed)        |
  +-----------------------------+------------------------------------------------------+------------------------------+
  | otherwise, an excluded      | `raw.wrapping_sub(e)`, decoded by `wrapping_add`     | one extra instruction per    |
  | value `e`                   | (`Shift(e)`)                                         | operand                      |
  +-----------------------------+------------------------------------------------------+------------------------------+

  The first three rules are tested with the exact `contains` probe and need no form. For `Shift`, `e` is the value past
  the hull of the domain's form (above it, else below it), else the excluded neighbor of a piece of the form (`lo - 1`,
  `hi + 1`, `lo - modulus`, `hi + modulus`) nearest to zero. Where the codes differ between widths (`usize` with
  `!{65_535, 4_294_967_295}`: `!raw` at 16 and 32 bits, `wrapping_sub(65_535)` at 64), each width's code is a
  `#[cfg(target_pointer_width)]` statement (`zz_values::by_width`).

- **Reads decode and writes encode only inside `StoragePlan`** (`niche_coded`, from `extract`, `storage_expression` and
  `refusable`). Writes are `NonZero::new` of the encoded value under `deny`, U2 under `allow` (ADR 0011); reads under
  `allow` assume the hull on the decoded value (U1).

- **The stored bits are not the value.** A `#[repr(transparent)]` wrapper read through FFI, `transmute` or `bytemuck`
  sees the encoded value, and a stored 0 is UB. The documentation states it.

### Pattern storage

`storage = pattern` stores `::core::pat::pattern_type!(P is lo..=hi)` over the accepted domain's hull, which must be the
same at every pointer width and narrower than the raw type, at any size. rustc and LLVM know the range at every load and
parameter with no decoding, and every value past the hull is a niche (`Option<Option<W>>` keeps the size too).

- **Requirements:** `with = nightly` (ADR 0010), checked first
  (`` pattern storage is a nightly feature; add `with = nightly` ``); `unsafe_code = allow` (U6, ADR 0011;
  `` pattern storage needs `unsafe_code = allow` ``); and the field owned as for enum storage. The flag puts the
  nightly-only output on the type's declaration; the crate that declares the type still enables
  `#![feature(pattern_types)]` itself, which typekin cannot do, and needs nothing else (rustc 1.102.0-nightly 2026-11-28
  has no separate `pattern_type_macro` feature).
- **Writes and reads** are U6 (ADR 0011): validation or a proof, then `transmute` behind a debug-build hull test that
  panics with `Failure::Unstorable`; there is no refusable write. Reads assume nothing.
- **What a pattern type lacks** (rustc 1.102.0-nightly 2026-11-28): no `PartialEq`, `Eq`, `Hash` or `Debug`, and its
  `Clone` is an internal compiler error at monomorphization ("failed to resolve instance"). Typekin writes `Copy`,
  `Clone` and same-type `==` itself (ADR 0019), so constants of such a type do not match as patterns.
- **Pattern types should replace niche storage** once stable: same gains, no decoding cost (Evidence). Until then niche
  storage is the stable choice.

### Writes the storage refuses

- **Refused writes join validation's rejection.** Where the storage has a safe constructor that returns `Option`
  (`StoragePlan::refusable`: enum storage always, `NonZero` and niche storage under `unsafe_code = deny`), validated
  construction writes through it inside the validated branch, and its `None` takes the same invalid branch as a rejected
  value (`Validation::construct_stored`): `try_make` returns `Err`, `_or_panic` panics with the validation's message
  (ADR 0007). LLVM merges the two tests, so the storage's test disappears even where it cannot see that validation
  excludes the value (a `mul(3)` atom).
- **Paths without a check in every build** (`_proven`, `_within`, built results) keep a write that panics:
  `zero cannot be stored` (`Failure::Zero`) for `NonZero` storage, `value outside the stored range`
  (`Failure::Unstorable`) for enum, narrow, niche and pattern storage.
- **`#[track_caller]` follows** (ADR 0019): a constructor that returns a rejected value as `Err` (`try_make`, `try_map`,
  `_or_err`, a friend's `try_make`) carries it only where the storage's write can still panic
  (`Maker::rejecting_write_panics`).

### Bitflag value types

A bitflag value type keeps the primitive unless its nested `integral = [..]` asks for `storage = enum` or
`storage = niche`; `narrow` and `pattern` are rejected there, `NonZero` storage cannot arise, and its reads assume
nothing (ADR 0028).

### The type documents itself

rustc's `improper_ctypes` lints do not flag a `#[repr(transparent)]` wrapper over a `#[repr(u8)]` enum or a `NonZeroU16`
passed by value in `extern "C"` definitions and declarations (nightly 1.102.0, 2026-12-01), so the declaration
`#[repr(transparent)] struct Percent(u8)` alone misleads at an FFI boundary. The annotated integral or float item's own
documentation therefore gets up to two generated paragraphs, after the item's doc comments (`Maker::type_docs`, decided
2026-12-11):

- **`# Domain`**, on every validated type (`ValidationCfg::summary`): the accepted domain as written, the `valid`
  callbacks, `refine`'s published domain where it differs (ADR 0006), and what a failing operation does: it panics and
  the fallible forms report it, or under the `checked` profile (ADR 0008) nothing generated panics.
- **`# Layout`**, where the stored bits are not the raw type's or reads assume a hull (`StoragePlan::layout_doc`): what
  is stored (enum, `NonZero`, niche with its encoding per pointer width where that differs, narrow, pattern), which bit
  patterns are valid, U1's assumed hull under `unsafe_code = allow` (ADR 0011), that building the type from other bits
  is undefined behavior and the lints stay silent, so the raw primitive crosses FFI and `try_make` builds it, and which
  key keeps the primitive (`storage = default`, `without = non_zero`, `unsafe_code = deny`, which also drops U1's read
  assumption). Primitive storage without U1 gets none.

Bitflag value types and packed records are declared by their families and get neither. A consumer cannot observe a doc
attribute, so unit tests (`t_integral`, `layout_doc_*`, `domain_doc_*`) pin the text.

### Limits

LLVM learns one interval plus single excluded values, and nothing at opt-level 0. Holes, `mul`, callbacks and closure
under an operation stay typekin's proofs (ADR 0005). No signature depends on what LLVM folds.

## Evidence

### What each storage tells LLVM

Probe (stable 1.99.1, x86-64, opt-levels 1 and 2):

+----------------------------------+----------------------------------------------------+-----------------------------+
| Storage                          | Code                                               | Result                      |
+==================================+====================================================+=============================+
| enum `#[repr(u8)]`,              | `1 <= raw && raw <= 100`                           | folded to `true`            |
| discriminants `1..=100`, passed  |                                                    |                             |
| by value                         |                                                    |                             |
+----------------------------------+----------------------------------------------------+-----------------------------+
| same, loaded from `&[Pct]`       | same                                               | folded; only the slice      |
|                                  |                                                    | bounds check remains        |
+----------------------------------+----------------------------------------------------+-----------------------------+
| same                             | `x / raw`                                          | no zero test (`divb` alone) |
+----------------------------------+----------------------------------------------------+-----------------------------+
| same                             | `[u8; 101][raw]` in user code                      | no bounds check             |
+----------------------------------+----------------------------------------------------+-----------------------------+
| same                             | safe construction                                  | `lea; cmp; cmov`: one range |
|                                  | `match raw { 1 => V1, …, _ => None }`, input a     | test                        |
|                                  | `u8`                                               |                             |
+----------------------------------+----------------------------------------------------+-----------------------------+
| enum `#[repr(i8)]`, `-127..=0`   | `raw / b` after testing `b != 0`                   | the `MIN / -1` test is gone |
+----------------------------------+----------------------------------------------------+-----------------------------+
| `NonZeroU32`, `NonZeroI32`       | `x / b.get()`                                      | no zero test; signed keeps  |
|                                  |                                                    | `MIN / -1`                  |
+----------------------------------+----------------------------------------------------+-----------------------------+
| plain `u32`                      | `a / b`                                            | zero test and panic call    |
|                                  |                                                    | remain                      |
+----------------------------------+----------------------------------------------------+-----------------------------+

+-----------------------------------+-----------------+----------------------------+--------------------------------+
| Encoding                          | LLVM learns     | Cost                       | Layout                         |
+===================================+=================+============================+================================+
| enum, `#[repr(raw)]`, one variant | the exact hull  | compile time grows with    | size, alignment and scalar ABI |
| per value of the hull             |                 | the hull; reads free       | unchanged; niches appear       |
|                                   |                 | (`as`)                     |                                |
+-----------------------------------+-----------------+----------------------------+--------------------------------+
| `NonZero`                         | `raw != 0`      | none                       | unchanged                      |
+-----------------------------------+-----------------+----------------------------+--------------------------------+
| niche                             | `raw != e`      | one encode per write, one  | unchanged; `Option<W>` keeps   |
|                                   |                 | decode per read            | W's size                       |
+-----------------------------------+-----------------+----------------------------+--------------------------------+
| narrow primitive                  | the narrow      | none                       | `size_of` changes              |
|                                   | type's range    |                            |                                |
+-----------------------------------+-----------------+----------------------------+--------------------------------+
| pattern type (nightly)            | the exact hull  | none                       | unchanged; every value past    |
|                                   |                 |                            | the hull is a niche            |
+-----------------------------------+-----------------+----------------------------+--------------------------------+

### The safe `match` is not free

Measured with rustc nightly, x86-64, opt-levels 1, 2, 3 and s: where the constructor's input comes from a narrower type
(`u8 as u32`, a `Within` or `typekin` friend), LLVM compiles `match raw { 0 => Some(V0), … }` into a jump table or a
lookup-table load instead of one range test; a guarded `match`, reversed arms and a constant array behave the same. A
range test and `transmute` (U5) fold. `STORAGE_MATCH_OPERATIONS` pins it (rustc 1.102.0-nightly 2026-12-10, x86-64,
opt-levels 1, 2, 3, s and z): enum storage over `1..=200` on a `u32` built from a `u8` by the safe `match` under `deny`
keeps a lookup-table load where the default's U5 equals a hand-written range test. This is why automatic enum storage
needs `unsafe_code = allow`, the default.

### Compile cost of enum storage

rustc 1.102.0-nightly 2026-11-28, x86-64, 20 `u16` wrappers per crate, best of three clean builds of the crate, cost per
type over `storage = default`:

+-------+----------------------------------------+-----------------------------------+
| Hull  | `allow` (`transmute`), debug / release | `deny` (`match`), debug / release |
+=======+========================================+===================================+
| 256   | 3 ms / 3 ms                            | 6 ms / 8 ms                       |
+-------+----------------------------------------+-----------------------------------+
| 1 024 | 10 ms / 10 ms                          | 24 ms / 24 ms                     |
+-------+----------------------------------------+-----------------------------------+
| 4 096 | 39 ms / 39 ms                          | 125 ms / 132 ms                   |
+-------+----------------------------------------+-----------------------------------+

One typekin expansion takes about 6 ms. A prototype that built every value with a `match` cost 7 ms at 256 values, 32-45
ms at 1 024 and 172-315 ms at 4 096 (stable 1.99.1, opt-levels 1 and 2); deriving more traits on its enum (`Debug`,
`Hash`, `Ord`) roughly doubled the 4 096 row.

### Compile cost of the 2026-12-12 storage cuts

`xscript/phase8_bench/bench.py --runs 5`; method, toolchain, and trees as in ADR 0022's Evidence (least / median of
`cargo +nightly check` after `touch`, `-Zmacro-stats` expansion bytes). No flag restores either cut, so each compares
`cf7f0a0` with `0720b2a`:

- **`Wrapping<P>` storage.** 100 `#[typekin::wrapping] struct W(u32)`: `cf7f0a0` 1.93 / 1.99 s and 10,023,850 bytes,
  `0720b2a` 1.56 / 1.62 s and 8,016,030 bytes. The same commit took 100 default `integral` `u32`s from 2.03 / 2.07 s and
  10,540,570 bytes to 1.70 / 1.76 s and 8,634,850 bytes (the opt-in `core_*` groups and the rest, ADR 0022), changes
  `wrapping` shares. The difference of the two differences is the storage's own: 0.04 s, within noise, and 102,100
  bytes, 1% of the `wrapping` expansion.
- **`storage = enum` capped at 256.** 20 `u16` wrappers with `storage = enum` under the default `unsafe_code = allow`:
  at `cf7f0a0` a 256-value hull (`domain = ..=255`) checks in 0.51 / 0.53 s with 2,971,760 bytes and a 4096-value hull
  in 1.09 / 1.14 s with 4,634,160 bytes, 29 ms more per type. `0720b2a` rejects the 4096-value hull
  (`enum storage needs a hull of at most 256 values`) and checks the 256-value one in 0.45 / 0.46 s with 2,380,660 bytes
  (the commit's other changes). The cap changes nothing for a declaration it accepts.

### Refused writes

rustc nightly, x86-64, probes for `try_make`, `map`, `+` and `FromStr` on `(1..=200) & !mul(3)` (`u8`), `10..=90`
(`u32`) and `(1..=200) & !{7, 9}` (`i16`): identical at opt-level 3 under `allow`; under `deny` with `storage = enum`
(the `match` constructor) never longer, and shorter at opt-level 1 (`try_make` on the `mul(3)` domain: 19 to 9
instructions) and s. `NonZero` storage under `deny`: `Code64` in the `DOMAIN_INT` assembly case
(`(-5..12 | 87..) & !{10} & !mul(3)` on `i64`) matches hand-written code without `NonZero` at opt-levels 1, 2, 3 and s.

### Assembly cases

The `STORAGE` case (ADR 0040, rustc 1.102.0-nightly 2026-11-28, x86-64):

- enum storage: an index without a bounds check, a divisor without a zero test and a validation that folds, each against
  hand-written code, at opt-levels 1, 2, 3, s and z, with `unsafe_code = deny` controls that keep their checks;
- pattern storage (`STORAGE_PATTERN_OPERATIONS`): the same three probes against hand-written code that states the hull
  with `assert_unchecked` (U1): identical at opt-levels 2, 3, s and z, and shorter at opt-level 1, where LLVM keeps the
  bounds check and the zero test the assumption should remove, while the parameter's range removes them;
- the safe `match` (`STORAGE_MATCH_OPERATIONS`, rustc 1.102.0-nightly 2026-12-10): enum storage over `1..=200` on a
  `u32` built from a `u8` under `deny` keeps a lookup-table load where the default's U5 equals a hand-written range
  test, at opt-levels 1, 2, 3, s and z;
- niche storage: a comparison and a register-only chain of fallible constructions (the `accum` hazard below) per
  encoding, against hand-written code on the encoded `NonZero`: identical at opt-levels 1, 2, 3, s and z. The
  hand-written chain must build a `Result` as `try_make` does; a direct `match` on the condition compiles differently at
  opt-levels 1, s and z;
- narrow storage's enum (`STORAGE_NARROW_OPERATIONS`, rustc 1.102.0-nightly 2026-12-11): an index, a divisor and a
  validated write of `1..=200` on a `u32` against hand-written code on a `u8` that states the hull with
  `assert_unchecked` (U1), as narrow storage of the primitive does: identical at opt-levels 2, 3, s and z, never longer
  at opt-level 1.

### Narrow storage's enum

`xscript/storage_asm/compare.py` (rustc 1.102.0-nightly cb1dc3302 2026-12-11, x86_64-unknown-linux-gnu, `--release` with
one codegen unit at opt-levels 1, 2, 3, s and z; before: `wt/base10` at `3a7f03d`, narrow storage always the primitive;
after: the enum). One build per opt-level, deterministic, so no statistic. `size_of::<Option<W>>()`:

+--------------------------------+--------+-------+
| `storage = narrow` wrapper     | before | after |
+================================+========+=======+
| `..=200` on `u32` (`u8`)       | 2      | 1     |
+--------------------------------+--------+-------+
| `-100..=100` on `i64` (`i8`)   | 2      | 1     |
+--------------------------------+--------+-------+
| `1000..=1100` on `u32` (`u16`) | 4      | 2     |
+--------------------------------+--------+-------+

Of the 14 narrow probes (reads by value and through a reference, an index, a divisor, validated writes, a comparison, a
halving, `+`, a proven `sequential` sum, a slice sum, `try_make(..).ok()`), every one at every opt-level is identical
before and after or shorter after: at opt-level 1 the divisors drop the zero test (11 to 5 instructions), and the proven
sum and `try_make(..).ok()` lose one instruction; `try_make(..).ok()` returns the one-byte `Option` (4 instructions
after, 4 or 5 before).

### Niche encodings: measurements

These measurements chose the niche encoding and kept niche storage opt-in.

#### Setup

- i9-12900K, one P-core (`taskset -c 8`), `powersave` governor with turbo. L1d 48 KiB and L2 1.25 MiB per P-core, L3 30
  MiB.
- rustc 1.99.1 stable (58cf8f9c3 2026-10-13) and 1.102.0-nightly (f5cedb83a 2026-11-07). `opt-level = 3`,
  `codegen-units = 1`, no LTO, default `x86-64` target (SSE2 only; `-C target-cpu=native` was not tested).
- A throwaway crate outside the repository, not kept. Each storage mirrors typekin's generated shape:
  `#[repr(transparent)]`, `#[inline(always)]` accessors, validation then `NonZero::new` with a panic on zero. Workloads
  are generic `#[inline(never)]` functions. Built with `cargo +stable build --release --offline` (the pattern type with
  `cargo +nightly build --release --offline --features ranged`), run as
  `taskset -c 8 target/release/shifted_bench u32|u64|i32|i64`; assembly from
  `cargo +stable rustc --release --offline -- --emit asm -C llvm-args=-x86-asm-syntax=intel`.
- Every case runs a warm-up call, then 9 samples interleaved across storages; each sample covers about 64 M elements
  (sort: 16 M; pointer chases: 4 M steps). The tables show the median. Before timing, the harness checks that every
  storage returns the same result as plain storage; no run reported a mismatch.
- Values are random and below 2\^31. `Option` vectors are 50% `None` at random. Element counts are 4 Ki, 256 Ki, 4 Mi
  and 32 Mi; with plain `Option<u32>` that is 32 KiB, 2 MiB, 32 MiB and 256 MiB, and half that with a niche.
- † marks rows where some storage's min-max spread exceeds 15% of its median. Most are at 4 Mi elements, which straddle
  the 30 MiB L3.

#### Encodings measured

+------------+---------------------------------------------------+------------------------------+--------------------+
| Name       | `u32`, `u64` (domain `..=MAX - 5`)                | `i32`, `i64` (domain         | 0 stands for       |
|            |                                                   | `MIN + 5..`)                 |                    |
+============+===================================================+==============================+====================+
| plain      | `raw`                                             | `raw`                        | (no niche)         |
+------------+---------------------------------------------------+------------------------------+--------------------+
| shift      | `raw + 5`                                         | `raw - (MIN + 4)`            | `MAX - 4`,         |
|            |                                                   |                              | `MIN + 4`          |
+------------+---------------------------------------------------+------------------------------+--------------------+
| not        | `!raw`                                            |                              | `MAX`              |
+------------+---------------------------------------------------+------------------------------+--------------------+
| flip       |                                                   | `raw ^ MIN`                  | `MIN`              |
+------------+---------------------------------------------------+------------------------------+--------------------+
| swap       | `raw`, but 0 is stored as `MAX`                   | `raw`, but 0 is stored as    | `MAX`, `MIN`       |
|            |                                                   | `MIN`                        |                    |
+------------+---------------------------------------------------+------------------------------+--------------------+
| pattern    | `pattern_type!(u32 is 0..=MAX - 5)` (nightly      |                              | `MAX - 4..=MAX`    |
| type       | reference)                                        |                              |                    |
+------------+---------------------------------------------------+------------------------------+--------------------+

+---------------------------+------------------+-------------+---------------------+
| Storage                   | `size_of::<W>()` | `Option<W>` | `Option<Option<W>>` |
+===========================+==================+=============+=====================+
| plain `u32`               | 4                | 8           | 8                   |
+---------------------------+------------------+-------------+---------------------+
| any `NonZeroU32` encoding | 4                | 4           | 8                   |
+---------------------------+------------------+-------------+---------------------+
| pattern type `u32`        | 4                | 4           | 4                   |
+---------------------------+------------------+-------------+---------------------+
| plain `i64`               | 8                | 16          | 16                  |
+---------------------------+------------------+-------------+---------------------+
| any `NonZeroI64` encoding | 8                | 8           | 16                  |
+---------------------------+------------------+-------------+---------------------+
| pattern type `u64`        | 8                | 8           | 8                   |
+---------------------------+------------------+-------------+---------------------+

#### Workloads

+-----------------+------------------------------------------------------------------------------------------+
| Name            | What it measures                                                                         |
+=================+==========================================================================================+
| `sum_opt`       | `if let Some(w) = *x { s += w.raw() }` over `[Option<W>]`                                |
+-----------------+------------------------------------------------------------------------------------------+
| `sum_opt_map`   | the same sum written branch-free: `s += x.map_or(0, \|w\| w.raw())`                      |
+-----------------+------------------------------------------------------------------------------------------+
| `count_some`    | `v.iter().filter(\|x\| x.is_some()).count()` over `[Option<W>]`                          |
+-----------------+------------------------------------------------------------------------------------------+
| `count_roots`   | count `parent.is_none()` over `[Rec { id: u32, parent: Option<W> }]`                     |
+-----------------+------------------------------------------------------------------------------------------+
| `sum_vals`      | sum of `w.raw()` over `[W]`                                                              |
+-----------------+------------------------------------------------------------------------------------------+
| `count_lt`      | count `w.raw() < t.raw()` over `[W]`, `t` a runtime `W`                                  |
+-----------------+------------------------------------------------------------------------------------------+
| `sort`          | copy, then `sort_unstable_by_key(\|w\| w.raw())` over `[W]` (ns per element)             |
+-----------------+------------------------------------------------------------------------------------------+
| `add_validated` | `out[i] = W::try_make(a[i].raw().wrapping_add(b[i].raw()))` into `[Option<W>]`           |
+-----------------+------------------------------------------------------------------------------------------+
| `make_all`      | `out[i] = W::try_make(raw[i])`, one input in 16 outside the domain                       |
+-----------------+------------------------------------------------------------------------------------------+
| `chase`         | `i = t[i].raw() & mask` through a single-cycle permutation stored as `[W]` (ns per step) |
+-----------------+------------------------------------------------------------------------------------------+
| `chase_opt`     | the same chase through `[Option<W>]`                                                     |
+-----------------+------------------------------------------------------------------------------------------+
| `accum`         | `x = W::try_make(x.raw() + k).unwrap_or(x0)` repeated, in registers (ns per step)        |
+-----------------+------------------------------------------------------------------------------------------+

#### Findings

- **The gains do not depend on the encoding.** Every niche encoding halves `Option<W>`, and every one gains the same
  where `Option<W>` is stored:
  - memory-bound scans and writes: 1.4-1.9×;
  - working sets that drop below a cache level (`chase_opt` at 256 Ki and 4 Mi): 1.8-3.2× for 32-bit types, 1.2-1.6× for
    64-bit;
  - a struct with an `Option<W>` field: 1.46× even in L1 for 32-bit types.
- **The `if let` sum is a codegen effect.** `sum_opt` runs 2-3× faster with any niche at 4 Ki, where the branch
  predictor learns the repeating pattern, and 7-20× faster at larger sizes. LLVM leaves the plain loop scalar, with an
  unpredictable branch per element, and vectorizes most niche loops. Written branch-free (`sum_opt_map`), the plain loop
  compiles to `cmov` (scalar for 32-bit types, vectorized for `i64`), and the gap in cache shrinks to 0.77-1.63×.
- **Counting `Some` in L1 is slower with every niche layout**, the pattern type included (0.51-0.82×): a layout effect,
  not an encoding effect.
- **The encoding decides the cost on plain values:**
  - in the single-function probes, complement and sign flip compare at no cost. In vectorized loops this holds for `u32`
    not (`count_lt` 0.99-1.00) and `i64` flip (1.24-1.98), but not for `i32` flip (0.83-0.90) or `u64` not (0.80-0.92).
    A suspected but unverified cause: the baseline SSE2 instruction set has only a signed 32-bit vector compare and no
    64-bit one, so the cost would depend on which compare each layout needs;
  - sorting barely separates them: shift, not and flip all sort at 0.93-1.04×;
  - shift adds an instruction per operand of every comparison (`count_lt` 0.48-0.93);
  - swap is the slowest on plain values (sorting 0.49-0.92, `count_lt` down to 0.28);
  - plain arithmetic reads cost one instruction with every encoding: `sum_vals` in L1 at 0.55-0.75 (64-bit `not`/`flip`
    0.89-1.02), and a dependent `chase` in L1 at 0.75-0.98.
- **Hazard in register-only fallible chains.** In `accum`, sign flip ran at 0.60 (`i32`) and 0.33 (`i64`), and swap at
  0.25-0.48; complement ran at 1.00. In the `i64` flip loop LLVM materializes the niche-encoded `Option` result (0
  meaning `None`) and tests it again instead of reusing the validation's comparison, with branches on the dependency
  chain. Plain storage carries a separate flag. The operators' `Result` outputs under the `checked` profile (ADR 0008)
  use the same niche, so the assembly suite covers a register-only chain per encoding (above).
- **The pattern type has the gains without the costs**: `sum_vals` 0.99-1.12, `count_lt` 1.00-1.03, `sort` 0.98-1.00,
  `chase` 0.98-1.15, `accum` 0.99.
- **The size of the shift does not matter.** An earlier run of `u32` (stable, pointer chases at 64 M steps per sample)
  measured `raw + 1` like `raw + 5`: `sum_vals` 0.74-0.95 against 0.75-0.92, `add_validated` 0.86-1.80 against
  0.88-1.81, `accum` 0.76 against 0.77; `chase_opt` at 4 Mi 3.21 against 2.90.

#### Single-function code (assembly probes)

`u32` probes, x86-64, opt-level 3; instructions excluding `ret`. `add` is `W::try_make(a.raw().wrapping_add(b.raw()))`
returning `Option<W>`; `lt` is `a.raw() < b.raw()`; `eq7` is `a.raw() == 7`; `or0` is `o.map_or(0, |w| w.raw())`; `idx`
is `table[(a.raw() & 1023) as usize]`. No probe kept a panic path for the zero test.

+-------+-------+-------+-----+------+--------------+
| Probe | plain | shift | not | swap | pattern type |
+=======+=======+=======+=====+======+==============+
| `add` | 4     | 6     | 6   | 12   | 4            |
+-------+-------+-------+-----+------+--------------+
| `lt`  | 2     | 4     | 2   | 8    | 2            |
+-------+-------+-------+-----+------+--------------+
| `eq7` | 2     | 2     | 2   | 2    | 2            |
+-------+-------+-------+-----+------+--------------+
| `or0` | 3     | 3     | 4   | 3    | 3            |
+-------+-------+-------+-----+------+--------------+
| `idx` | 2     | 3     | 3   | 6    | 2            |
+-------+-------+-------+-----+------+--------------+

`i32` probes:

+-------+-------+-------+------+------+
| Probe | plain | shift | flip | swap |
+=======+=======+=======+======+======+
| `add` | 4     | 6     | 5    | 12   |
+-------+-------+-------+------+------+
| `lt`  | 2     | 4     | 2    | 9    |
+-------+-------+-------+------+------+
| `eq7` | 2     | 2     | 2    | 2    |
+-------+-------+-------+------+------+
| `or0` | 3     | 3     | 3    | 4    |
+-------+-------+-------+------+------+
| `idx` | 2     | 3     | 2    | 2    |
+-------+-------+-------+------+------+

`lt`, the comparison that separates the encodings:

``` asm
; u32 plain, u32 not (seta), i32 flip (setb), u32 pattern type
cmp     edi, esi
setb    al

; u32 shift (raw + 5); i32 shift adds -2147483644 and uses setl
add     edi, -5
add     esi, -5
cmp     edi, esi
setb    al

; u32 swap
cmp     edi, -1
sete    cl
cmp     esi, -1
setne   dl
cmp     edi, esi
setb    al
or      al, cl
and     al, dl
```

Other probes (`raw + 5` storage): `x == 7` folds to `cmp edi, 12`; `x / d` merges the zero test into `add esi, -5; je`.
With `raw + 1`, `lt` is `dec; dec; cmp` as well: LLVM does not use `stored != 0` to drop the decrement. Signed `abs`
costs two extra instructions under flip. A signed domain `-1000..=1000` with flip storage compiles `x < y` to
`cmp; setb` and `x == -7` to `cmp edi, 2147483641`.

#### Results

Speed relative to plain storage (plain in ns per operation); above 1 is faster.

`u32` (nightly, with the pattern type):

+-------------------+----------+-------------+-------+-------+-------+--------------+
| Workload          | Elements | plain ns/op | shift | not   | swap  | pattern type |
+===================+==========+=============+=======+=======+=======+==============+
| `sum_opt`         | 4 Ki     | 0.409       | 2.41  | 2.44  | 2.96  | 2.87         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_opt`         | 256 Ki   | 2.758       | 15.96 | 16.01 | 19.67 | 19.49        |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_opt`         | 4 Mi     | 2.899       | 15.30 | 14.95 | 18.52 | 18.06        |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_opt`         | 32 Mi    | 2.870       | 10.81 | 10.59 | 12.35 | 12.32        |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_opt_map`     | 4 Ki     | 0.156       | 0.90  | 0.91  | 1.13  | 1.09         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_opt_map`     | 256 Ki   | 0.183       | 1.06  | 1.07  | 1.31  | 1.28         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_opt_map` †   | 4 Mi     | 0.391       | 2.05  | 2.01  | 2.53  | 2.10         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_opt_map`     | 32 Mi    | 0.431       | 1.64  | 1.64  | 1.87  | 1.83         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_some`      | 4 Ki     | 0.074       | 0.52  | 0.51  | 0.52  | 0.52         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_some`      | 256 Ki   | 0.106       | 0.75  | 0.75  | 0.76  | 0.75         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_some` †    | 4 Mi     | 0.274       | 1.75  | 1.77  | 1.73  | 1.78         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_some` †    | 32 Mi    | 0.358       | 1.52  | 1.44  | 1.53  | 1.50         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_roots`     | 4 Ki     | 0.155       | 1.46  | 1.46  | 1.46  | 1.46         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_roots`     | 256 Ki   | 0.180       | 1.48  | 1.49  | 1.47  | 1.57         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_roots` †   | 4 Mi     | 0.532       | 1.73  | 1.77  | 1.78  | 1.79         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_roots`     | 32 Mi    | 0.558       | 1.51  | 1.53  | 1.52  | 1.52         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_vals`        | 4 Ki     | 0.073       | 0.71  | 0.72  | 0.53  | 0.99         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_vals` †      | 256 Ki   | 0.073       | 0.71  | 0.72  | 0.53  | 1.01         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_vals` †      | 4 Mi     | 0.106       | 0.89  | 0.62  | 0.68  | 1.12         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sum_vals`        | 32 Mi    | 0.194       | 0.91  | 0.90  | 0.82  | 1.00         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_lt`        | 4 Ki     | 0.169       | 0.83  | 1.00  | 0.71  | 1.00         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_lt`        | 256 Ki   | 0.169       | 0.82  | 0.99  | 0.71  | 1.00         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_lt`        | 4 Mi     | 0.190       | 0.75  | 1.00  | 0.76  | 1.03         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `count_lt`        | 32 Mi    | 0.262       | 0.90  | 1.00  | 0.82  | 1.00         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sort`            | 4 Ki     | 5.478       | 0.96  | 0.95  | 0.49  | 1.00         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sort`            | 256 Ki   | 9.870       | 0.95  | 0.96  | 0.53  | 0.98         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `sort` †          | 4 Mi     | 12.029      | 0.97  | 0.97  | 0.53  | 1.00         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `add_validated` † | 4 Ki     | 0.192       | 1.79  | 1.78  | 1.06  | 1.96         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `add_validated` † | 256 Ki   | 0.270       | 1.45  | 1.42  | 1.34  | 1.47         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `add_validated`   | 4 Mi     | 0.607       | 0.89  | 0.88  | 0.83  | 0.88         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `add_validated`   | 32 Mi    | 0.640       | 1.45  | 1.42  | 1.46  | 1.47         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `make_all`        | 4 Ki     | 0.157       | 1.64  | 2.22  | 1.68  | 1.99         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `make_all`        | 256 Ki   | 0.213       | 1.70  | 1.75  | 1.47  | 1.23         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `make_all`        | 4 Mi     | 0.478       | 0.82  | 0.88  | 0.86  | 0.83         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `make_all`        | 32 Mi    | 0.551       | 1.60  | 1.70  | 1.60  | 1.66         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `chase`           | 4 Ki     | 1.216       | 0.86  | 0.85  | 0.75  | 1.00         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `chase`           | 256 Ki   | 4.174       | 0.96  | 0.88  | 0.84  | 0.98         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `chase` †         | 4 Mi     | 31.458      | 1.02  | 0.83  | 1.05  | 1.15         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `chase`           | 32 Mi    | 85.131      | 1.00  | 0.99  | 1.00  | 1.01         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `chase_opt`       | 4 Ki     | 1.194       | 0.65  | 0.68  | 0.62  | 0.75         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `chase_opt`       | 256 Ki   | 9.709       | 1.92  | 1.93  | 1.85  | 1.93         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `chase_opt` †     | 4 Mi     | 50.028      | 1.84  | 2.45  | 1.92  | 2.47         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `chase_opt`       | 32 Mi    | 88.810      | 1.06  | 1.06  | 1.06  | 1.05         |
+-------------------+----------+-------------+-------+-------+-------+--------------+
| `accum`           | —        | 0.201       | 0.75  | 1.00  | 0.25  | 0.99         |
+-------------------+----------+-------------+-------+-------+-------+--------------+

`u64` (stable):

+-----------------+----------+-------------+-------+-------+-------+
| Workload        | Elements | plain ns/op | shift | not   | swap  |
+=================+==========+=============+=======+=======+=======+
| `sum_opt`       | 4 Ki     | 0.355       | 1.87  | 1.57  | 2.36  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 256 Ki   | 2.701       | 14.22 | 11.40 | 16.98 |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 4 Mi     | 2.967       | 7.74  | 7.46  | 7.90  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 32 Mi    | 2.956       | 7.29  | 6.80  | 7.40  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map` † | 4 Ki     | 0.239       | 1.25  | 1.04  | 1.58  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 256 Ki   | 0.246       | 1.30  | 1.06  | 1.59  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 4 Mi     | 0.708       | 1.96  | 1.74  | 1.91  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 32 Mi    | 0.744       | 1.73  | 1.66  | 1.81  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 4 Ki     | 0.138       | 0.82  | 0.81  | 0.81  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 256 Ki   | 0.212       | 1.26  | 1.26  | 1.24  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 4 Mi     | 0.642       | 1.83  | 1.86  | 1.89  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 32 Mi    | 0.651       | 1.69  | 1.72  | 1.71  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 4 Ki     | 0.153       | 1.01  | 1.00  | 1.01  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 256 Ki   | 0.308       | 1.39  | 1.42  | 1.38  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 4 Mi     | 0.945       | 1.43  | 1.43  | 1.41  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 32 Mi    | 0.969       | 1.44  | 1.44  | 1.45  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals` †    | 4 Ki     | 0.072       | 0.61  | 1.02  | 0.46  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 256 Ki   | 0.100       | 0.84  | 0.96  | 0.66  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals` †    | 4 Mi     | 0.255       | 0.81  | 0.93  | 0.74  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 32 Mi    | 0.332       | 0.91  | 0.99  | 0.84  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 4 Ki     | 0.161       | 0.48  | 0.80  | 0.28  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 256 Ki   | 0.160       | 0.49  | 0.81  | 0.28  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 4 Mi     | 0.348       | 0.74  | 0.92  | 0.52  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 32 Mi    | 0.372       | 0.74  | 0.92  | 0.54  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 4 Ki     | 5.476       | 1.04  | 0.93  | 0.50  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 256 Ki   | 10.538      | 1.00  | 0.97  | 0.56  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 4 Mi     | 13.389      | 1.02  | 0.98  | 0.58  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 4 Ki     | 0.341       | 0.80  | 0.80  | 0.61  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 256 Ki   | 0.507       | 0.31  | 0.31  | 0.21  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 4 Mi     | 1.250       | 1.46  | 1.47  | 1.42  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 32 Mi    | 1.272       | 1.49  | 1.48  | 1.43  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 4 Ki     | 0.273       | 0.75  | 0.89  | 0.90  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 256 Ki   | 0.441       | 0.31  | 0.33  | 0.20  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 4 Mi     | 1.119       | 1.72  | 1.76  | 1.65  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 32 Mi    | 1.135       | 1.66  | 1.69  | 1.62  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase`         | 4 Ki     | 1.189       | 0.98  | 0.84  | 0.74  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase`         | 256 Ki   | 7.564       | 1.04  | 1.04  | 1.01  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase` †       | 4 Mi     | 53.234      | 1.00  | 0.98  | 1.05  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase`         | 32 Mi    | 90.015      | 1.00  | 1.00  | 1.00  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 4 Ki     | 2.292       | 1.28  | 1.29  | 1.13  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 256 Ki   | 10.955      | 1.40  | 1.42  | 1.36  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt` †   | 4 Mi     | 75.715      | 1.51  | 1.51  | 1.49  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 32 Mi    | 90.028      | 1.00  | 1.00  | 1.00  |
+-----------------+----------+-------------+-------+-------+-------+
| `accum`         | —        | 0.198       | 0.73  | 1.00  | 0.25  |
+-----------------+----------+-------------+-------+-------+-------+

`i32` (stable):

+-----------------+----------+-------------+-------+-------+-------+
| Workload        | Elements | plain ns/op | shift | flip  | swap  |
+=================+==========+=============+=======+=======+=======+
| `sum_opt`       | 4 Ki     | 0.412       | 2.04  | 2.04  | 2.44  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 256 Ki   | 2.758       | 13.66 | 13.67 | 16.01 |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 4 Mi     | 2.855       | 12.97 | 13.18 | 13.80 |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 32 Mi    | 2.866       | 10.13 | 10.12 | 10.89 |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 4 Ki     | 0.152       | 0.77  | 0.77  | 0.91  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 256 Ki   | 0.173       | 0.87  | 0.88  | 1.03  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 4 Mi     | 0.386       | 1.79  | 1.81  | 2.09  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 32 Mi    | 0.412       | 1.47  | 1.46  | 1.60  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some` †  | 4 Ki     | 0.075       | 0.54  | 0.54  | 0.53  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 256 Ki   | 0.103       | 0.75  | 0.74  | 0.74  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 4 Mi     | 0.269       | 1.72  | 1.66  | 1.73  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 32 Mi    | 0.335       | 1.45  | 1.44  | 1.44  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 4 Ki     | 0.153       | 1.46  | 1.46  | 1.47  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 256 Ki   | 0.184       | 1.53  | 1.51  | 1.53  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots` † | 4 Mi     | 0.528       | 1.72  | 1.72  | 1.76  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 32 Mi    | 0.558       | 1.54  | 1.51  | 1.55  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 4 Ki     | 0.098       | 0.74  | 0.75  | 0.59  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 256 Ki   | 0.099       | 0.74  | 0.75  | 0.59  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals` †    | 4 Mi     | 0.135       | 0.87  | 0.89  | 0.71  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 32 Mi    | 0.211       | 0.91  | 0.92  | 0.79  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 4 Ki     | 0.140       | 0.83  | 0.83  | 0.67  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 256 Ki   | 0.139       | 0.84  | 0.83  | 0.67  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 4 Mi     | 0.154       | 0.79  | 0.84  | 0.70  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 32 Mi    | 0.231       | 0.90  | 0.90  | 0.80  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 4 Ki     | 5.162       | 0.96  | 0.96  | 0.77  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 256 Ki   | 9.672       | 0.97  | 0.97  | 0.84  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 4 Mi     | 11.874      | 0.97  | 0.98  | 0.87  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 4 Ki     | 0.158       | 1.76  | 1.52  | 0.80  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 256 Ki   | 0.250       | 1.45  | 1.43  | 1.24  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 4 Mi     | 0.578       | 0.88  | 0.90  | 0.77  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 32 Mi    | 0.614       | 1.47  | 1.46  | 1.46  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all` †    | 4 Ki     | 0.121       | 1.42  | 2.00  | 1.16  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 256 Ki   | 0.211       | 1.76  | 1.74  | 1.74  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 4 Mi     | 0.452       | 0.81  | 0.87  | 0.79  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 32 Mi    | 0.539       | 1.59  | 1.72  | 1.61  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase`         | 4 Ki     | 1.410       | 0.88  | 0.87  | 0.78  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase`         | 256 Ki   | 5.112       | 1.01  | 1.02  | 0.98  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase` †       | 4 Mi     | 25.362      | 1.16  | 0.75  | 1.07  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase`         | 32 Mi    | 85.170      | 1.00  | 1.01  | 1.00  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 4 Ki     | 1.403       | 0.71  | 0.72  | 0.66  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 256 Ki   | 10.032      | 1.94  | 1.85  | 1.78  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 4 Mi     | 54.078      | 2.13  | 2.68  | 2.21  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 32 Mi    | 89.555      | 1.05  | 1.05  | 1.05  |
+-----------------+----------+-------------+-------+-------+-------+
| `accum`         | —        | 0.202       | 0.74  | 0.60  | 0.46  |
+-----------------+----------+-------------+-------+-------+-------+

`i64` (stable):

+-----------------+----------+-------------+-------+-------+-------+
| Workload        | Elements | plain ns/op | shift | flip  | swap  |
+=================+==========+=============+=======+=======+=======+
| `sum_opt`       | 4 Ki     | 0.369       | 1.96  | 1.64  | 2.39  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 256 Ki   | 2.751       | 14.42 | 12.27 | 17.63 |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 4 Mi     | 2.995       | 7.86  | 7.71  | 8.48  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt`       | 32 Mi    | 2.981       | 7.02  | 6.89  | 7.48  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 4 Ki     | 0.247       | 1.32  | 1.11  | 1.61  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 256 Ki   | 0.258       | 1.39  | 1.18  | 1.63  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map` † | 4 Mi     | 0.701       | 1.86  | 1.72  | 1.86  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_opt_map`   | 32 Mi    | 0.728       | 1.72  | 1.68  | 1.83  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 4 Ki     | 0.139       | 0.81  | 0.81  | 0.81  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 256 Ki   | 0.213       | 1.23  | 1.23  | 1.23  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 4 Mi     | 0.634       | 1.89  | 1.88  | 1.93  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_some`    | 32 Mi    | 0.655       | 1.70  | 1.69  | 1.69  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 4 Ki     | 0.157       | 1.02  | 1.02  | 1.02  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 256 Ki   | 0.301       | 1.39  | 1.39  | 1.36  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 4 Mi     | 0.946       | 1.43  | 1.43  | 1.44  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_roots`   | 32 Mi    | 0.951       | 1.42  | 1.42  | 1.42  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 4 Ki     | 0.065       | 0.55  | 0.89  | 0.42  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 256 Ki   | 0.106       | 0.84  | 0.95  | 0.68  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 4 Mi     | 0.246       | 0.84  | 0.92  | 0.66  |
+-----------------+----------+-------------+-------+-------+-------+
| `sum_vals`      | 32 Mi    | 0.332       | 0.90  | 0.98  | 0.83  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 4 Ki     | 0.303       | 0.91  | 1.98  | 1.00  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 256 Ki   | 0.307       | 0.90  | 1.94  | 1.00  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 4 Mi     | 0.437       | 0.93  | 1.34  | 0.93  |
+-----------------+----------+-------------+-------+-------+-------+
| `count_lt`      | 32 Mi    | 0.478       | 0.93  | 1.24  | 0.97  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 4 Ki     | 5.405       | 0.96  | 0.97  | 0.84  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 256 Ki   | 10.539      | 0.98  | 0.99  | 0.90  |
+-----------------+----------+-------------+-------+-------+-------+
| `sort`          | 4 Mi     | 13.362      | 0.98  | 1.00  | 0.92  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 4 Ki     | 0.355       | 0.84  | 0.79  | 0.65  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 256 Ki   | 0.520       | 1.17  | 1.09  | 0.96  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 4 Mi     | 1.278       | 1.48  | 1.47  | 1.44  |
+-----------------+----------+-------------+-------+-------+-------+
| `add_validated` | 32 Mi    | 1.284       | 1.44  | 1.48  | 1.42  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 4 Ki     | 0.289       | 0.69  | 0.85  | 1.06  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 256 Ki   | 0.450       | 1.06  | 1.32  | 1.54  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 4 Mi     | 1.129       | 1.68  | 1.75  | 1.68  |
+-----------------+----------+-------------+-------+-------+-------+
| `make_all`      | 32 Mi    | 1.152       | 1.64  | 1.69  | 1.64  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase`         | 4 Ki     | 1.212       | 0.86  | 0.86  | 0.75  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase` †       | 256 Ki   | 8.575       | 0.95  | 0.96  | 0.95  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase` †       | 4 Mi     | 65.221      | 1.00  | 1.00  | 0.97  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase`         | 32 Mi    | 90.687      | 1.00  | 1.00  | 1.00  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 4 Ki     | 2.346       | 1.23  | 1.32  | 1.17  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 256 Ki   | 12.702      | 1.36  | 1.39  | 1.35  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt` †   | 4 Mi     | 85.336      | 1.24  | 1.25  | 1.24  |
+-----------------+----------+-------------+-------+-------+-------+
| `chase_opt`     | 32 Mi    | 91.764      | 1.00  | 1.00  | 1.00  |
+-----------------+----------+-------------+-------+-------+-------+
| `accum`         | —        | 0.203       | 0.73  | 0.33  | 0.48  |
+-----------------+----------+-------------+-------+-------+-------+

#### Unexplained results

- `u64` `add_validated` and `make_all` at 256 Ki: the run above measured every niche encoding at 0.20-0.33×, while an
  earlier run measured `raw + 5` at 1.18× and 1.15× with the same code and the same plain time (0.507 against 0.502 ns).
  The spreads are small within each run. A suspected but unverified cause: the placement of the three arrays in memory
  (4 KiB aliasing between loads and stores) differs between runs. It should be rechecked before relying on this row
  either way.
- Rows at 4 Mi elements straddle the L3 and carry most † marks; the pointer chases there are sensitive to page
  placement.
- `add_validated` and `make_all` at 4 Mi are slower with a niche (0.77-0.90×) for 32-bit types (`u32` in every run),
  although the niche writes half the bytes.

## Rejected alternatives

- **Storage chosen by flags** (`with = enum_storage`, `without = enum_storage`, `with = narrow_storage`,
  `with = niche_storage`, `with = pattern_storage`). Implemented first and replaced by the `storage` key (`42b03b9`).
  The storages are alternatives, one per wrapper, so the flags needed extra rules (two explicit storages were an error,
  `… are alternatives; choose one`, and an explicit one turned the default off); one key with one value states both by
  its grammar, and `storage = default` names the opt-out.
- **An explicit `with = as_ref` keeping the primitive instead of failing** beside automatic enum storage. Replaced by an
  error naming `storage = default` with the `storage` key (`42b03b9`); no further reason was recorded. The key is the
  one way to choose the storage.
- **Enum storage by default under `unsafe_code = deny`.** Its safe `match` compiles to a jump or lookup table
  (Evidence); under `deny` it is `storage = enum`.
- **Enum storage for large hulls.** Compile cost grows with the hull (above); a `u32` hull is out of reach.
- **Deriving `Debug`, `Hash` or `Ord` on the enum.** Roughly doubles compile cost at 4 096 values; traits go through
  `raw()`.
- **`assert_unchecked` instead of storage.** Needs `unsafe`; it is U1 (ADR 0011), which complements enum storage: the
  storage type states the range at every load and parameter, also across calls, and gives niches.
- **A narrower primitive by default.** It changes `size_of`.
- **Niche storage on by default.**
  - It changes the stored bit pattern. A `#[repr(transparent)]` wrapper read through FFI, `transmute` or `bytemuck`
    would see the encoded value, and a stored 0 is UB; `NonZero` storage keeps the bits equal to the value.
  - It costs on code that never stores `Option<W>`: in-cache reductions run at 0.55-0.75× of plain, dependent chains
    lose about one cycle per step.
  - Typekin's erasure promise (ADR 0040) compares generated code against raw code; decoded reads are not free.
- **Shift the whole gap (`raw + 5`), for every excluded value.** No extra niche on stable. Comparisons between two
  values cost two extra instructions (`add; add; cmp`). `Shift(e)` remains only where neither complement nor sign flip
  applies.
- **Swap: store `raw`, except store 0 as an excluded value.** It keeps the bits of every value but 0, so FFI is still
  not safe. It is the slowest encoding on plain values: sorting `u32` at 0.49-0.53×, a chain of `try_make` at 0.25×,
  comparisons with eight to nine instructions instead of two.
- **A configurable niche encoding.** The rules above pick the cheapest encoding the domain allows.
- **`rustc_layout_scalar_valid_range_*`.** Would express the real range, but nightly 1.102 rejects it in user crates
  ("attributes starting with `rustc` are reserved"), and it needs `unsafe`.
- **Pattern types instead of niche storage.** Nightly-only and incomplete, with `transmute` on every write and read;
  pattern storage is the opt-in for nightly crates and niche storage the stable choice.
- **`storage = pattern` on its own, without `with = nightly`.** A crate without the feature gate then failed in rustc,
  not at the key. One flag shows, and one `without` removes, everything unstable a type's output uses besides constness
  (ADR 0010).
- **Declaring `struct Id(NonZeroU32)`, or inferring `NonZero` from `valid` callbacks.** Callbacks are opaque; a
  primitive field plus validation gives no `Option<T>` niche. Requirement: "if the effective domain excludes zero, we
  will use a NonZero\* type."
- **`non_zero` as a plain boolean, or `without = non_zero` weakening the domain.** Storage and semantics are separate
  concerns.
- **Rewriting public fields.** Silently changes a public type and lets consumers depend on storage internals.
- **`Wrapping<P>` storage for the `wrapping` profile** (removed 2026-12-12). The field was `Wrapping<P>` (or
  `Wrapping<NonZeroP>`) under an effective `wrapping` profile. It kept enum, narrow, niche and pattern storage away from
  `wrapping` types, needed a structural-`==` exception (`Wrapping`'s `PartialEq` is not `const`), and lowered to the
  primitive's `wrapping_*` in `const` code anyway. `wrapping` now computes with the primitive's `wrapping_*` on the
  storage any profile gets, as `circular` and `delta` do (ADR 0014).
- **Storage per operation slot.** One Rust type has one field representation.
- **`with = non_zero` on integral wrappers** (removed 2026-12-12). It added `value != 0` to validation and required
  `NonZero` storage, which a domain without zero (`1..`, `!{0}`) states and selects itself. Packed records keep their
  own `with = non_zero`, which rustc proves from the fields (ADR 0029); it sets `NonZeroPolicy::Require` internally.
- **`storage = enum` up to 4096 values** (capped at 256 on 2026-12-12). The explicit key now has the automatic limit,
  `ENUM_STORAGE_MAX`.

## Consequences

- User `unsafe` that transmutes an out-of-hull primitive into an enum- or pattern-stored wrapper (narrow storage's enum
  included), or an encoded 0 into niche storage (FFI, `bytemuck`, `transmute`), is undefined behavior; with primitive
  storage under `unsafe_code = deny` it is only an invalid value (ADR 0011). `Option<W>` can shrink. Both are
  documented.
- `NonZero` inference and enum, narrow and pattern hulls depend on the domain resolver being exact at 16, 32 and 64 bits
  (ADR 0003); a hull that differs between widths keeps the other storage.
- Niche storage pays where `Option<W>` (or `Result<W, ()>`, which uses the same niche) sits in memory: collections,
  struct fields, caches, lookup tables. Elsewhere it costs. Users choose it per type; the documentation states both
  sides and the changed bit pattern.
- Tests: `test_enum_storage.rs` (one test per construction path for a value outside the hull, `outside_the_hull`:
  validating paths reject it, a `Within` source outside its domain stops at the debug-build proof check, and the storage
  write rejects it in every build); `test_niche_storage.rs` (layout and stored bits per encoding via `transmute`, round
  trips at the domain's edges and at the value moved onto 0, decoded operators, ordering, equality, `Hash`, parsing, a
  generic and a bitflag wrapper); `test_pattern_storage.rs` (layout, `Option<Option<W>>`, round trips at the hull's
  edges, a hole, a generic wrapper, a constant, operators, `Clone`, equality, ordering, `Hash`); the niche encoding per
  pointer width (`USIZE_NICHE_ENCODING`); diagnostics in `t_integral` and `t_bitflag`; Miri (ADR 0011); the `STORAGE`
  assembly case with `unsafe_code = deny` negative controls (method in ADR 0040).
