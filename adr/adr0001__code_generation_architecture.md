# ADR 0001: Code-generation architecture

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-13)
- Related: `typekin/`, `typekin-macros/`, `typekin-rt/`; `typekin-macros/src/lib.rs` (`expand`, `expand_hideable`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`Named`, `parse_choice`, `Site`, `REJECTIONS`, `KonstRow`, `derive_attr`,
  `inlines_validation`), `typekin-macros/src/zmachinery/zz_flags.rs` (`FlagRow`, `FlagRow::preset_on`,
  `FlagRow::preset_off`, `Flag::of`, `Flags`), `typekin-macros/src/zmachinery/zz_names.rs`,
  `typekin-macros/src/integral/maker.rs` (`ekran`, `validate`, `validate_call`), `typekin-macros/src/integral/items.rs`
  (`make_is_valid`), `typekin-macros/src/zmachinery/zz_hide.rs` (`Imports`, `callback`, `Envelope::emission`),
  `typekin-macros/src/zmachinery/zz_quote.rs`, `typekin-macros/src/ztests/unit/t_quote.rs`,
  `typekin-macros/src/ztests/unit/t_order.rs`, `typekin-macros/src/ztests/unit/t_hide.rs`,
  `typekin-macros/src/ztests/e2e/test_shadowed_prelude.rs`, `xscript/shared_bench/bench.py`, `AGENTS.md` (Implementation
  conventions), `typekin/src/lib.rs` (compile-time tip), `xscript/macro_cost_bench/bench.py`; ADR 0010, ADR 0012, ADR
  0013, ADR 0014, ADR 0019, ADR 0020, ADR 0022, ADR 0024, ADR 0026, ADR 0030, ADR 0037, ADR 0038, ADR 0039, ADR 0040

## Context

Typekin generates a lot of code from several families (integral and float, bitflag, packed, text, marker trees,
friends). These are the structural choices about how that code is written: how the crates and modules are laid out, what
models a generated item, how names, flags and rejected keys are kept, and how emitters and their output are ordered.
Several were tried the other way first.

Before the one-owner rule, every concept was written down several times in the source (see Evidence), and the emission
order differed from site to site while being treated as public output.

## Decision

### Crates and modules

- **Three crates.** `typekin` is the crate users depend on: it re-exports every macro of `typekin-macros` and, with its
  `rt` feature, `typekin-rt` as `typekin::rt` (ADR 0038). `typekin-macros` is the proc-macro crate with its tests and
  examples. `typekin-rt` holds the runtime traits generated code implements under `with = rt`.
- **Entry points are thin.** `src/lib.rs` holds the `#[proc_macro_attribute]` entry points and their rustdoc, nothing
  else. Each one follows the family-local shape: parse the configuration and the item, validate them, and emit the item
  and the generated code through the shared machinery (integral may rewrite storage and append marker fields).
- **A family split into parts, and an engine several families share, is a directory.** The approved levels are
  `src/integral/`, `src/text/`, `src/domain/`, `src/zmachinery/` (with `rt/` and its test-only `render/`), and
  `src/ztests/` (`unit/`, and `e2e/` with its `machinery/`; ADR 0039). A new generator family may add its own directory
  at the root; any other new level (a directory, a module file under another module, a `mod` declared from a non-root
  module, a `#[path]` module) needs the user's approval. A family without parts stays one file at the root
  (`src/bitflag.rs`, `src/packed.rs`, `src/friendship.rs`, `src/marker_tree.rs`).
- **`mod.rs` declares, a named child holds the code.** A `mod.rs` holds only module declarations (with their attributes)
  and comments. A directory's own code lives in a child named for what it holds (`integral/maker.rs`,
  `domain/syntax.rs`, `rt/base.rs`), never in `mod.rs` and never in a child named after its parent. Children drop their
  parent's prefix (`integral/cfg.rs`, not `integral/integral_cfg.rs`); a part split off a root file is named after it
  with a suffix. The float emitters are `integral::float` (`integral/float.rs`), a child of `integral` that sees its
  private items.
- **`zz_` marks shared machinery,** never a macro entry point; the `zz_*` files live in `src/zmachinery/`. Shared
  machinery (`zz_*`, `src/domain/`, and `src/zmachinery/rt/` apart from `render/`) never imports a family module. A
  `zz_*` file that serves one family without a directory ends with that family's name (`zz_methods_bitflag`) and imports
  only that family; a module that serves a family with a directory lives in it.

### Every concept has one owner

A concept is a table row, an enum with one name table, or one emitter. Plain data rows sit beside `quote!` templates and
say what to emit; templates emit it. A row is a constant, never a closure, and no macro is added to write rows. Emitters
iterate the tables; no per-site list or order array is kept beside one.

- **Names are types.** A family of names that logic compares, matches, stores or looks up is an enum whose text lives in
  one row table: `Named::TABLE` rows of `(variant, text)` with the default `name()`, `of()` and `items()`
  (`zz_lib::Named`): `FnName`, `Key`, `N`, `F`, `Capability`, `ProfileKind`, `PanicAt`, `MathProvider`, operators, and
  the other single-word choices. `parse_choice::<T: Named>` parses a single-word value (keywords included:
  `storage = enum`) and builds "expected `a`, `b`, or `c`" from the table. User input is converted with `of()` once at
  the parse boundary; logic never compares an `Ident`'s `to_string()` or a `&str` against a literal.

- **A lone name is a constant.** A name used in one or two places is a module-level `const` (`MUL`, `SHAPE`), not an
  enum. Text stays inline only for diagnostics, docs, `Debug` output, tokens inside `quote!`, an identifier emitted at a
  single place, Rust syntax checks (`self`, `super`, `crate`, `Self`), and data tables that are themselves the single
  boundary (`zz_lit`'s keyword lists, the float constants).

- **Flags are hand-written enums over a bitset.** Each family's flag enum (`IntegralFlag`, `TextFlag`, `BitFlag`, …)
  implements `Flag` with one `FlagRow { flag, name, on, user }` table: its name, whether a configuration starts with it,
  and whether `with`/`without` may name it. A preset flag (`FlagRow::preset_on`, `preset_off`) belongs to the profiles
  alone (ADR 0014): `Flag::of`, the parse boundary, never returns it, so `with`/`without` report its name as an unknown
  flag, and the name shows only in `Debug` output. `Flags<F>` is a `u128` (at most 128 flags per family), and
  `FlagSettings<F>::parse` is the one parser of a level's `with`/`without` lists (duplicates and `with`/`without`
  conflicts are errors). What the flags control is each family's ADR; which flags exist at all is ADR 0022.

- **Constness groups are rows.** `Konsts` has one `KonstRow { konst, stable }` per group: whether `konst = stable` makes
  the group `const` (ADR 0010 owns what the groups mean).

- **Generated names come from a names table.** Each family's key enum (`IntegralName`, `BitflagName`, `TextName`,
  `FriendsName`, …) implements `zz_names::NameKey`. An emitter that spells a generated public name, or one a user can
  choose, writes `let seal = names.get(IntegralName::SealTrait);` rather than `format_ident!` or `fresh_ident`. The
  table keeps the defaults and their spans; no logic compares a generated name, decisions use the key. The one exception
  checks the names a user chose (`error = Name`, `value_name`, `seal`): each is compared, at the key, with the type and
  every other item typekin declares beside it (`{Type}ParseError`, a bitflag's value type, `{Type}Values`, a `friends`
  protocol's capability traits, the other chosen names), and a chosen name may not take the reserved `__` prefix
  (`zz_names::check_beside`, run as `Envelope::export` adds each re-export). rustc would otherwise report `E0428` at the
  attribute.

- **Generated names cannot capture the caller's.** Isolation comes first, reserved names second. The hidden module sees
  the caller's names only where the expansion names them (`zz_hide::Imports`, ADR 0013): a callback through an
  expression-local glob import, impls naming a caller type through a glob in their `const _` scope, and the module only
  for a declaration that needs it. Every name generated code introduces is written reserved: a type-namespace name that
  can meet a user's (a protocol trait such as `__Make`, `__Seal`, `__AddRhs`, a runtime token, a private helper item
  such as `__{Type}Storage`, a Serde visitor) takes a `__` prefix, as do generic parameters (`__T`, `__F`, `'__de`) and
  every generated binding (`__value`, `__raw`, `__rhs`); `Self` names the type wherever the scope allows. A binding in a
  refutable pattern (a `match` arm, `if let`, `while let`) is also written `__value @ _`: Rust reads a bare identifier
  that names a constant, a static, or a unit struct or variant as a constant pattern, which in a refutable position
  compiles and silently matches only that value, while `@ _` forces a binding, so such a name in scope (a caller's
  `const __value`, or another macro's) is error E0530. An irrefutable binding needs no guard: a constant there is
  already an error (a refutable pattern, or mismatched types). Where no caller name reaches, the bindings are released
  as the module's code is written (`zz_quote`, typekin's copy of `quote!`, under the setting
  `zz_hide::Envelope::emission` installs): `__value` is written `value` without its `@ _`, unless `value` is a keyword,
  is an identifier of the attribute or item, names an item beside the type, or is one of the names typekin's own code
  writes bare (`zz_quote::NEVER_RELEASED`: fields of the types it generates, such as the bitflag iterators' `index`).
  `t_quote` checks every fixture against the former release pass (`unreserve`, kept there as the oracle) given the same
  list, so a name missing from it fails the test. Blocks holding the glob import (a whole `const _` scope at `Block`)
  and the literal macro's `macro_rules!` arms, which expand among the caller's names, keep theirs, and so does
  everything where the module holds the glob. `Span::mixed_site()` alone is not enough: it keeps a caller's callback
  from resolving to a local, but a caller's lowercase `const`, `static`, or unit struct of the local's name still turns
  the binding into a pattern. Primitives are written `::core::primitive::u8` (`N`, `F`, and `Num` are `ToTokens`), which
  a caller's `type u8 = u16;` cannot shadow; `#[repr(..)]` keeps the bare name. The same holds for the source typekin
  emits verbatim, the proof engines `domain/within_const.rs` and `integral/rescale_const.rs`: their parameters and
  locals are `__`-prefixed, guarded in refutable patterns (their compiled copies and the runtime's allow
  `clippy::redundant_pattern`), and their primitives `::core::primitive::u128`. Names starting with `__` are typekin's;
  a caller's own `__` names may collide (`src/ztests/e2e/fx_hygiene.rs`), at worst as a compile error, and a key may not
  choose one.

- **`with = human_readable`** opts a declaration into readable expansions. The spelling of typekin's own identifiers
  drops the reserved prefix, including helper items, generic parameters, lifetimes, and the names in the proof engines.
  A keyword or a name taken in the declaration can use a single leading underscore. The setting covers the entire
  declaration, including embedded generators, but never rewrites interpolated caller tokens. It does not relax hiding or
  remove the guards on refutable bindings in imported scopes. Names in the surrounding module are not all knowable at
  expansion, so this mode trades collision resistance for readability. Leave it off by default.

- **Rejected keys are a table, reported at the key.** `parse_inner` reads every `key = value` list at a `Site` (`Root`,
  `FixedProfile`, `Nested`, `Packed`, `Text`, `Refine`). `REJECTIONS` holds `(Site, Key, message)` rows, and
  `rejection(site, key)` is asked before the family sees the key, so a key a site rules out is reported at the key, not
  at the call site or the value:

  ``` text
  error: unsafe_code belongs on the bitflag root, not in integral = [..]
  ```

  A key the family does not take is named by the site where that is clearer (`` `packed` does not support `KEY` ``,
  `` `refine = [..]` takes `domain` and `valid`, not `KEY` ``) and is an unknown attribute elsewhere.

- **Operations, forwards and profiles are rows.** `OpSpec` rows in `OPS` (the operators), `CoreFwd` rows in the integer
  group tables (`CORE_BITS`, …, `CORE_STRICT`), `CORE_FLOAT`, `FLOAT_MATH`, `CORE_ASCII` (every generated function that
  calls the primitive function of its own name, shared by the integral and float forwards, the runtime's primitive
  layer, and `domain` typing), and one `ProfileSpec` per profile in `PROFILES`. How a row becomes generated code (slots,
  `Maker::compute`, construction, `translate`) is ADR 0020.

- **Each table asserts its order.** Every table keeps one compile-time assertion that row `i` holds variant `i`, so a
  new name is a variant plus its row:

  ``` rust
  const _: () = {
      let table = Key::TABLE;
      let mut index = 0;
      while index < table.len() {
          assert!(table[index].0 as usize == index);
          index += 1;
      }
  };
  ```

- **Where a change lands:**

  - a flag: a variant and its `FlagRow` (a user flag, or a preset flag the profiles set), plus the category lists it
    belongs to (`RESTRICTED_OPERATORS`, `INT_ONLY_FLAGS`, …);
  - a constness group: a `Konsts` variant and its `KonstRow`;
  - a wrapper-wide key: a `Key` row, a `WrapperWide` field with its `parse_attr` arm, and a `REJECTIONS` row for each
    site that must reject it;
  - an operator: an `OpSpec` row in `OPS`, its `IntegralFlag::of_op` arm, and its preset flag and `Konsts` variants;
  - an integral or float forward: a `CoreFwd` row, not a new `quote!` block;
  - a profile: a `ProfileKind` variant with its name and its `ProfileSpec` row;
  - a storage kind: a `Base` arm of `StoragePlan`, the only path that reads or writes the value field (ADR 0012);
  - a constructor: a call of `Maker::construction` with its `Check` and `OnInvalid`, not a hand-written check (ADR
    0020).

- **Tokens, not re-parsed strings.** Paths and types stay as tokens or `Ident`s so they keep their spans
  (`value_name: Option<Ident>`, `lowered_type`), and errors attach to the most relevant input span through the
  `MkErr`/runner machinery.

### Emitters and output order

- **An emitter is a `&self` method returning one trait or impl group,** with its flag check as an early return. The
  orchestrators (integral's `ekran` with its sections `ekran_declarations`, `ekran_items` and `ekran_impls`; text's and
  bitflag's `ekran`) are section lists. Logic functions stay under about 100 lines; only data tables and single straight
  `quote!` impls (`ekran_iter`) are longer.
- **One canonical order, one promise.** Every macro emits the annotated item first; every generated module, type, trait,
  impl, function, macro, constant and re-export follows it. The hidden module (ADR 0013) comes first and the item is its
  first item (`t_order.rs`). After the item come declarations, protocol traits, inherent items, and trait impls; inside
  a section the order follows the tables (for operations: rows, slots, forms; ADR 0020). That order is deterministic,
  but only "the annotated item comes first" is promised; the rest may change between versions.
- **Per-kind domain code.** The integer and float normalizers and emitters are separate (`domain/int.rs`,
  `domain/float.rs`): the files are split by kind, not by stage. Only identical helpers are shared (`kleene`,
  `group_in_order`, `collapse`, `listing` in `domain/syntax.rs`).
- **The three friend-protocol emitters stay separate** rather than one configurable emitter (ADR 0024); the `of<T>`
  makers likewise.
- **Fully qualified paths.** Generated code reaches prelude names through `::core` (`::core::option::Option`,
  `::core::result::Result::Ok`, `::core::iter::Iterator`, `::core::clone::Clone`, …), standard macros by path
  (`::core::panic!`), and text's `String` and `Vec` through its configured `::std` or `::alloc` root (ADR 0030), so a
  caller item that shadows a prelude name, a standard macro, or the `core`, `std` and `alloc` crates neither breaks nor
  changes the expansion. `derive` and `derive_const` are prelude macros too, so they are emitted by path
  (`#[::core::prelude::v1::derive(..)]`, `zz_lib::derive_attr`); built-in attributes (`inline`, `repr`, `doc`, …) cannot
  be shadowed and stay bare. `test_shadowed_prelude.rs` (fixture `fx_shadowed_prelude.rs`) declares every family's items
  under such shadows, in the defining module and in the hidden module that glob-imports it, including a `std = false`
  text through the `e2e` target's `extern crate alloc`.
- **Rustdoc of the fixed-profile macros and `float`** refers to `integral`'s configuration and names only the
  differences ("it takes the item and every configuration argument of \[`integral`\] except `profile`").
- **Parameter naming:** generated and internal method parameters are named `that`, not `other` (the user's request; no
  reason recorded).
- **Refactors leave the output alone.** A refactor keeps the set of generated items and the tokens inside each item
  unchanged, compared with `expandem` over every `src/ztests/e2e` file with a typekin attribute, order-insensitively and
  ignoring trailing commas and spacing. An intended output change is its own decision.
- **Validation is written once where its copies cost.** A validated integral or float wrapper emits one private
  `#[inline(always)]` `__is_valid(raw) -> bool` (names table, reserved `__`), `const` wherever a const item may run
  validation. Checks that never run in release builds (the `debug_assert!`s of `_proven`, `_within`, `_rescaled`, and
  the clamping constructors) and checks that run only in constant evaluation (`WITHIN_TABLE`, the `Within` proofs' table
  tier, ADR 0026) call it. Checks that run in release builds (`try_make`, the `_or_panic` family, `FromStr`, `map`,
  `within_read`, the bitflag root's nested validation) repeat the condition while it has at most 128 tokens
  (`zz_lib::inlines_validation`, decided once per wrapper) and call `__is_valid` above that: a bool-returning call
  changes optimized code, and a small condition's copies cost nothing measurable (Evidence). `typekin` friends'
  constructors keep their own checks, which skip what the friend implies (ADR 0025).
- **No compatibility or migration code.** Typekin assumes no users before 1.0.0: a breaking syntax change ships without
  aliases, legacy parsing, or diagnostics that explain what changed.

## Evidence

On 2026-11-08, before the one-owner rule: the operator set was listed in about 17 places, the 185 function names three
times each, every flag three to four times. A new integral flag touched 5 places in `integral/cfg.rs`, a new constness
group 4 in `zz_lib.rs`, a new wrapper-wide key 15 to 18 sites in six files, a new operator about 10 tables, a new
forward a hand-written `quote!` block, and a new storage kind `StoragePlan` and its bypasses. About eleven constructors
each spelled out "check the raw value, construct, else fail", and four representations of an integer value set
coexisted.

The source did not get smaller, against the estimate made beforehand (about 29.2k lines in the macro sources before and
after): the tables and shared emitters removed about 750 lines, and the slot/`compute`/`translate` model and the
function-attribute rule (ADR 0019) added them back while the old helper layer and both operator paths still stood. The
gain is one place per concept, not fewer lines.

### `__is_valid`

`xscript/shared_bench/bench.py --runs 5` (rustc 1.102.0-nightly cb1dc3302 2026-12-11, x86_64-unknown-linux-gnu, a
consumer's `cargo check` in the dev profile, so the proc macro unoptimized; 100 wrappers per shape; the least and the
median of 5 runs, alternated between the trees on a shared, loaded machine; expansion from `-Zmacro-stats`, the whole
crate). Base is `3a7f03d`; "always" calls `__is_valid` at every check (commits `a6033e9`..`799291e`, with ADR 0026's and
ADR 0024's changes); "final" inlines conditions of at most 128 tokens at the checks that run in release builds
(`4622236`):

+------------------------------------+---------+--------------+--------------+------------+-------------+
| shape                              | tree    | `check` best | `check` med. | exp. lines | exp. bytes  |
+====================================+=========+=============:+=============:+===========:+============:+
| `domain = {200 values}` on `u32`   | base    | 9.67 s       | 9.86 s       | 359,240    | 53,916,350  |
+------------------------------------+---------+--------------+--------------+------------+-------------+
|                                    | always  | 7.11 s       | 7.32 s       | 276,840    | 18,569,270  |
+------------------------------------+---------+--------------+--------------+------------+-------------+
|                                    | final   | 7.20 s       | 7.40 s       | 276,840    | 18,569,270  |
+------------------------------------+---------+--------------+--------------+------------+-------------+
| `domain = 1..=1000` on `u32`       | base    | 2.16 s       | 2.19 s       | 248,220    | 11,358,970  |
+------------------------------------+---------+--------------+--------------+------------+-------------+
|                                    | always  | 2.13 s       | 2.15 s       | 248,420    | 11,361,290  |
+------------------------------------+---------+--------------+--------------+------------+-------------+
|                                    | final   | 2.18 s       | 2.19 s       | 248,420    | 11,373,890  |
+------------------------------------+---------+--------------+--------------+------------+-------------+

A roster's condition (about 200 comparisons) was copied into about ten constructors: one copy cuts its expansion from
539 KB to 186 KB per wrapper and `cargo check` by about a quarter. A one-interval condition is a dozen tokens; sharing
it changes nothing measurable (the added `__is_valid` is 0.1% of the expansion).

The always-call version failed assembly comparisons (ADR 0040; `test_domain_asm`, `test_error_asm`, `test_cross_asm`)
that the inline condition passes: a bool-returning helper materializes the condition as a value, whose short circuits
LLVM then folds differently. In `asm_case_domain_int.rs`, `wrapped_bounded` (`(abs in ..=1000) & !mul(7)`) took 11
instructions against the raw 9 at opt-levels 2 and 3 (an `abs` by `neg`/`cmovs` in place of `lea`/`cmp`;
`domain_int_is_never_longer_than_written` failed too) and 13 against 12 on AArch64 at opt-level 3; `wrapped_code` and
`wrapped_code64` (`(count_ones in {1}) | (rem_euclid(16) in {3})`) differed at opt-levels `s` and `z` on the host and
`z` on ARMv7. In `asm_case_error.rs`, `wrapped_error_from_str` (`..=60000`) differed at opt-levels 1, `s`, and `z` (17
instructions against 15 at `z`). The largest condition of any assembly case, `(-5..12 | 87..) & !{10} & !mul(3)`, has
about 45 tokens: 128 keeps every case inline with room, while a roster of a dozen values or more is shared.

### Bindings released as they are written

`xscript/macro_cost_bench/bench.py --runs 3 --label L --typekin TREE --cases u32v100 int100 float100 bitflag100 text100 friend100 hole100`,
once per tree, each a `git archive` of the commit (rustc 1.102.0-nightly fb83c26bd 2026-12-12, x86_64-unknown-linux-gnu,
the `check` profile with the proc macro unoptimized, 100 declarations per shape, the best of 3 runs; seconds,
`cargo check` wall time / `macro_expand_crate`). "None" is `0720b2a` (before bindings were released at all), "pass" is
`6ad8747` (the release pass over the finished implementation, `unreserve`), "retry" is `f347325` (the release as each
binding is written, an expansion written again where typekin's own code met a released name, and a `Block` scope written
twice and split), and "emission" is the release as each binding is written with the names typekin's own code writes bare
listed (`NEVER_RELEASED`), `!=` not counted as a macro's `!`, and a `Block` scope kept reserved whole.

| shape                                    | none        | pass        | retry       | emission    |
| ---------------------------------------- | ----------- | ----------- | ----------- | ----------- |
| `u32v100`: `integral(domain = 1..=N)`    | 2.34 / 0.76 | 3.40 / 1.84 | 2.45 / 0.90 | 2.35 / 0.79 |
| `int100`: `integral`                     | 1.83 / 0.60 | 2.72 / 1.48 | 1.96 / 0.72 | 1.85 / 0.62 |
| `float100`: `f64` with a domain          | 1.59 / 0.51 | 2.34 / 1.24 | 1.70 / 0.61 | 1.61 / 0.53 |
| `bitflag100`: `bitflag(repr = u8)`       | 1.79 / 0.48 | 2.51 / 1.19 | 2.39 / 1.08 | 1.81 / 0.50 |
| `text100`: `len`, `chars`                | 0.50 / 0.14 | 0.73 / 0.39 | 0.52 / 0.17 | 0.50 / 0.15 |
| `friend100`: a caller-type `Make` friend | 2.32 / 0.75 | 5.56 / 3.98 | 6.96 / 5.37 | 2.35 / 0.78 |
| `hole100`: `(1..=N) & !{3}`              | 2.29 / 0.75 | 3.29 / 1.76 | 3.22 / 1.69 | 2.31 / 0.79 |

The release written as each binding is pushed costs at most 0.04 s of expansion per 100 declarations, against 0.25 to
3.2 s for the pass. Matching the pass exactly needed what "retry" pays: the pass kept every binding reserved that
typekin's own code met, which it learns only once the expansion is written (`bitflag100`'s iterators write `index` and
`source` bare; `hole100` writes `__value != 3`, whose `!` the pass read as a macro's), so those expansions were written
twice; and a `Block` scope was written twice and parsed by `syn` to split it (`friend100`). The fixed list, the `!=`
rule, and a whole reserved `Block` scope remove both.

### An optimized proc macro

Typekin's expansion runs on every rebuild of a consumer crate, and cargo builds proc macros unoptimized in the `dev`
profile; the crate docs (`typekin/src/lib.rs`) and the README recommend `[profile.dev.build-override] opt-level = 3`.
Measured 2026-12-12 on branch `wt/cost` (this repository with the Phase 10 macro-cost changes) with
`xscript/macro_cost_bench/bench.py --runs 3`, once plain and once with `--opt3`: best of 3 of `touch` and
`cargo +nightly rustc --profile check -- -Ztime-passes` with the dependencies built; rustc 1.102.0-nightly (cb1dc3302
2026-12-11), x86_64-unknown-linux-gnu, 32 threads. Seconds, `cargo check` wall time / `macro_expand_crate`:

+-----------------------------------------------+---------------+---------------+
| Case                                          | unoptimized   | `opt-level 3` |
+===============================================+==============:+==============:+
| 200 `bitflag(repr = u8)`, three variants      | 3.78 / 0.98   | 3.62 / 0.64   |
+-----------------------------------------------+---------------+---------------+
| 100 `integral(domain = 1..=N)` on `u32`       | 2.35 / 0.76   | 2.13 / 0.47   |
+-----------------------------------------------+---------------+---------------+
| 100 `saturating(domain = 1..=N)` on `u32`     | 1.07 / 0.35   | 0.93 / 0.22   |
+-----------------------------------------------+---------------+---------------+
| 60 `integral` on `u32` with a lens union      | 1.40 / 0.47   | 1.17 / 0.28   |
+-----------------------------------------------+---------------+---------------+
| 100 `Within` targets of one wrapper source    | 2.99 / 0.99   | 2.56 / 0.55   |
+-----------------------------------------------+---------------+---------------+
| one `f64` domain of 4800 intervals            | 2.13 / 0.42   | 1.93 / 0.22   |
+-----------------------------------------------+---------------+---------------+

Expansion takes 34 to 48% less, `cargo check` 4 to 16%: the rest is rustc on the output. The first build after a clean
pays once for the optimized proc macro and its dependencies: a crate of one wrapper checked from scratch in 2.9 s
unoptimized and 10.4 s optimized (`CARGO_BUILD_JOBS=6`).

## Rejected alternatives

- **Typed code model ("lang" DSL).** `lang/{def,block,generate}.rs` and `value_ops.rs` (`Konst`, `Inline`, `Func`,
  `Trait`, `Where`, `BinOp`, `Merge` fold), plus `Generator*`/`Impl*` objects in `src/dumpster`. Added in `455cb27`,
  deleted in `3468e9a` ("cleanup"); no reason was recorded. It was half-commented-out from the start and had a
  copy-paste bug (`ImplPartialOrd` emits `PartialEq`). The files remain under `455cb27:crates/typekin/src/`. Rows
  describe what to emit, templates emit it.
- **`mk_flags!` structs of bools** (trimmed in `2f0ccb7`, replaced in `7f20e09`). Its `parse_from`, `get`, `&str` arms
  and `@str` arm were dead or broken; "the line count breaks even; the gain is that flags become data". AGENTS.md: do
  not create macros solely to reduce repetition.
- **Enums for every name.** User: "Don't go crazy though, for a single use case… maybe a global const is better than an
  enum which pollutes the namespace."
- **Flat module tree.** Every module a file directly in `src/`, split-off parts as suffixed files
  (`zz_domain_closure.rs`, `zz_domain_within.rs`, `zz_profile_integral.rs`), and nested directories needing the user's
  permission. Implemented first (the layout of `bce25fc`) and replaced by the directories above at the user's request.
  The flat layout had forced naming workarounds: making `zz_profile` generic by injecting the integral grammar would not
  have removed the coupling (`IntegralFlags` stays imported), and renaming it `integral_profile.rs` would have made
  readers look for a macro entry point there.
- **`float.rs` through `#[path]`** while staying private under `integral`. It "would keep everything private but let the
  file location disagree with the module path". Under the flat layout the integral internals (`Ctx`, `Maker`,
  `IntegralTarget`, `impl_header`, `fresh_ident`, `closed_result`) were widened to `pub(crate)` instead; the directory
  layout makes `float` a child module without `#[path]`.
- **`ctx: &Ctx` on every emitter, and `let mut stream; if flag {…}`.** There is one `Ctx::new`, and the argument was
  always `&self.ctx`; an emitter is a `&self` method with an early return.
- **Shared domain normalizer (`BoundRules`, about −190 lines) and emitter skeleton (about −70).** "every line it touches
  is a tie-break that feeds the zero probe and therefore `NonZero` storage. Not worth it." The emitters must also stay
  token-identical. Stage split: "Split by kind rather than by stage, because floats are already split that way."
- **Shared Serde skeleton (`zz_serde.rs`).** It cost more lines than it saved (ADR 0037).
- **Other sharing, refused to keep the output identical or readable:** a central flag-check table (a closure per entry),
  an `#[inline(always)]` helper ("part of the visible item shape"), a cross-family fmt helper (four parameters for two
  two-line impls), merged friend conversion bodies ("Same shape, different tokens"), cross-family "view" emitters,
  folding `ClosureOp` into `OpSpec`, generating the `checked_*`/`wrapping_*` forward rows from operator × policy, and
  merging analyses that only look alike (structural `Neg`/`abs` proofs, `clamp`, the untyped probes, the float class
  analysis). `domain/within_const.rs` is emitted verbatim and stays out of the tables; the per-family flag enums,
  `deny_flags` rules, friend grammars, and text's value-list membership stay per family.
- **Text forwards as `CoreFwd` rows.** They take a different receiver, have generic `where` clauses, and mutate by
  consuming `self`; text keeps its own method table (`TextSite`, ADR 0030).
- **A per-site list of the keys `packed` takes.** `packed` names every key it does not take; the site only says that
  such a key is reported by name.
- **The full emission order as public output.** Each orchestrator's order once counted as output while the order
  differed from site to site, so emitting from the tables in one canonical order would have been a breaking change at
  every site. Only "the annotated item comes first" stays promised.
- **Migration/compat framing.** User: "There is 'no current user'. Hence no migration."
- **Trailing impl block on the struct** (`#[integral] struct Foo(u32) { fn bar(){} }` → `struct` + `impl`). Implemented,
  then reverted at the user's request; no reason recorded.

## Consequences

- `name()`, `of()` and `items()` are trait methods: a file that calls them imports `zz_lib::Named`.
- A table does not get the exhaustiveness check a `match` had. The index assertion catches a misplaced row; a variant
  added at the end without a row surfaces as an unknown name.
- At most 128 flags per family, from the `u128` bitset.
- Duplication across the three protocol emitters and the two domain kinds is accepted; changes to them are checked with
  `expandem` diffs.
- No compatibility code: breaking syntax changes ship with no migration diagnostics, and former syntax is unknown
  syntax.
- Generated items moved relative to each other once when the canonical order was introduced; the checked-in `_exp.rs`
  examples follow whatever order the tables give.
