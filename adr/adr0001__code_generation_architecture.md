# ADR 0001: Code-generation architecture

- Status: Accepted (implemented; the 2026-12-17 revision (four crates, engines compiled once, the handle only for the C1
  fallback) is not yet implemented)
- Date: 2026-11-04 (revised 2026-12-13; 2026-12-15: names inside the hidden module unprefixed, private helpers on the
  carrier; 2026-12-17: `typekin-proof`, engines compiled once, the carrier for typekin's own helpers only; overlays'
  settings instead of preset flags)
- Related: `typekin/`, `typekin-macros/`, `typekin-rt/`, `typekin-proof/`; `typekin-macros/src/lib.rs` (`expand`,
  `expand_hideable`), `typekin-macros/src/zmachinery/zz_lib.rs` (`Named`, `parse_choice`, `Site`, `REJECTIONS`,
  `KonstRow`, `derive_attr`, `inlines_validation`), `typekin-macros/src/zmachinery/zz_flags.rs` (`FlagRow`, `Flag::of`,
  `Flags`), `typekin-macros/src/zmachinery/zz_names.rs`, `typekin-macros/src/integral/maker.rs` (`ekran`, `validate`,
  `validate_call`), `typekin-macros/src/integral/items.rs` (`make_is_valid`), `typekin-macros/src/zmachinery/zz_hide.rs`
  (`Anchor`, `Envelope::emission`), `typekin-macros/src/zmachinery/zz_carrier.rs`,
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

- **Four crates** (2026-12-17, not yet implemented; until then three, without `typekin-proof`). `typekin` is the crate
  users depend on: it re-exports every macro of `typekin-macros`, `typekin-proof` as `typekin::proof`, and, with its
  `rt` feature (default on), `typekin-rt` as `typekin::rt`; `typekin::prelude` holds the runtime prelude and the three
  `Kin` traits (ADR 0041). `typekin-macros` is the proc-macro crate with its tests and examples. `typekin-rt` holds the
  runtime traits generated code implements (ADR 0038). `typekin-proof` (`no_std`, no features, versioned apart and
  slowly) holds the domain types, the `IntKin`/`FloatKin`/`TextKin` traits, and the proof engines; every expansion mode
  depends on it, at compile time only (ADR 0026).
- **Engines compiled once.** The proof engines (the subset check, table walk, message builders, closure enumeration,
  rescale hull and map) are `const fn`s of `typekin-proof`: generated code calls them, and `typekin-macros` calls the
  same functions for its expansion-time decisions and unit sweeps. No engine text is emitted into an expansion or
  rendered into the runtime (ADR 0026, ADR 0038). Until the revision they live in `domain/within_const.rs` and
  `integral/rescale_const.rs`, compiled into `typekin-macros` and emitted verbatim.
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
  (`zz_lib::Named`): `FnName`, `Key`, `N`, `F`, `Capability`, `OverlayKind`, `PanicAt`, `MathProvider`, operators, and
  the other single-word choices. `parse_choice::<T: Named>` parses a single-word value (keywords included:
  `storage = enum`) and builds "expected `a`, `b`, or `c`" from the table. User input is converted with `of()` once at
  the parse boundary; logic never compares an `Ident`'s `to_string()` or a `&str` against a literal.

- **A lone name is a constant.** A name used in one or two places is a module-level `const` (`MUL`, `SHAPE`), not an
  enum. Text stays inline only for diagnostics, docs, `Debug` output, tokens inside `quote!`, an identifier emitted at a
  single place, Rust syntax checks (`self`, `super`, `crate`, `Self`), and data tables that are themselves the single
  boundary (`zz_lit`'s keyword lists, the float constants).

- **Flags are hand-written enums over a bitset.** Each family's flag enum (`IntegralFlag`, `TextFlag`, `BitFlag`, …)
  implements `Flag` with one `FlagRow { flag, name, on, user }` table: its name, whether a configuration starts with it,
  and whether `with`/`without` may name it. A setting only overlays have a say about (operators, `map`, the counter API,
  the clamping constructors) belongs to the overlays alone (ADR 0014): `Flag::of`, the parse boundary, never returns it,
  so `with`/`without` report its name as an unknown flag, and the name shows only in `Debug` output. `Flags<F>` is a
  `u128` (at most 128 flags per family), and `FlagSettings<F>::parse` is the one parser of a level's `with`/`without`
  lists (duplicates and `with`/`without` conflicts are errors). What the flags control is each family's ADR; which flags
  exist at all is ADR 0022.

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

- **Generated names cannot capture the caller's.** Isolation comes first: no caller name reaches the hidden module by
  import, since typekin anchors every caller path it writes there (ADR 0013). So a name typekin declares or binds inside
  the module needs no prefix, and none has one:
  - bindings (`value`, `raw`, `rhs`; `@ _` guards gone), generic parameters and lifetimes (`T`, `F`, `H`, `'de`);
  - items of the `const _` scopes: protocol traits (`Seal`, `Make`, `AddRhs`), tokens (`Token`), producers, the bitflag
    iterators, Serde visitors;
  - module-level helpers beside the item: storage enums (`{Type}Storage`), text's owner trait, the carrier
    (`{Type}Items`), an embedded tree's seal;
  - the carrier's items: every private helper (below), and until the 2026-12-17 revision every published item (ADR
    0026);
  - the proof engines' items (`within_subset`, `rescale`) while they are emitted; their parameters and locals keep the
    `__` they are written with in `domain/within_const.rs` and `integral/rescale_const.rs`, which typekin also compiles.
    In `typekin-proof` they are called, not emitted, and need no prefix.

  The only names a caller's code can meet inside the module are those spelled like an identifier the caller wrote: a
  tree node, a generic parameter, a chosen name (`error = Name`). A generated name equal to an identifier of the
  attribute or the item as written is taken (`zz_hide::Written`, as before) and keeps the `__` spelling instead (`__T`
  beside `struct W<T>`, `__Seal` beside a tree node `Seal`); `zz_quote` decides it as each name is written (`Emission`),
  for template identifiers and names-table names alike. Fields of types typekin generates that its own code writes bare
  keep their binding reserved (`zz_quote::NEVER_RELEASED`; `t_quote` checks the list).

  Names keep the reserved `__` where they are not inside the module, or a caller's code can meet them: the hidden module
  itself (`__port`, ADR 0013), the one associated item typekin adds to a type beyond its API (`__TYPEKIN`, ADR 0026;
  after the 2026-12-17 revision only on a text type with a literal macro in the stable modes, the C1 fallback), the text
  literal proof re-exported beside the type (`__{Type}Literal`), and the literal macro's export and arms, which expand
  among the caller's names (`__typekin_{name}_<hash>`, `__TYPEKIN_LIT_<HASH>`, `__value @ _`; ADR 0034). Names starting
  with `__` are typekin's; a caller's own `__` names may collide (`src/ztests/e2e/fx_hygiene.rs`), at worst as a compile
  error, and a key may not choose one. Primitives are written `::core::primitive::u8` (`N`, `F`, and `Num` are
  `ToTokens`), which a caller's `type u8 = u16;` cannot shadow; `#[repr(..)]` keeps the bare name.

- **Private helpers live on the carrier, never on the type.** A type's inherent namespace is crate-wide: a caller's own
  `impl Port { … }` anywhere in the crate collides with an inherent item typekin adds (E0592). So the type holds its API
  (ADR 0018) and the handle, and every item only typekin's code calls is an associated item of the carrier `{Type}Items`
  (ADR 0026), unprefixed and without `typekin` in its name: the validating constructors (`or_panic`, `or_err`, `make`,
  `result_or_panic`), the skipping ones (`proven`, `make_proven`, `within`, `rescaled`), `is_valid`, `within_check`,
  `typekin` friends' constructors (`friend_{n}`, `friend_try_{n}`), text's checks (`check`, `check_from`, `check_serde`,
  `rejected_character`, `reported_character`, `literal`, `literal_proven`), packed's field validation, the literal
  macro's guard (`lit_<hash>`, reached through the handle), and the proof constants a type computes for itself
  (`WITHIN_PROOF_{n}`, `IMPLIED_{n}`, `REFINE_PROOF`, `CLOSURE_PROOF_{n}`, `LAYOUT_ASSERT`). The carrier has the item's
  generic parameters, so generic proof constants stay associated constants. Its bodies name the type `Type::<Args>`
  (turbofish, valid in type and expression position) where the type's own impls write `Self`.

  Since the 2026-12-17 revision (not yet implemented) the carrier holds typekin's own helpers only, and the type's own
  expansion names it directly: what other expansions read is the type's `IntKin`, `FloatKin`, or `TextKin` impl (ADR
  0026), and the handle remains only for the C1 fallback, a text type with a literal macro outside `konst = nightly`,
  whose `literal` and `literal_proven` other expansions reach through it. The literal guard becomes the domain's
  declaration hash (ADR 0034).

- **`with = human_readable`** opts a declaration into readable expansions. The spelling of typekin's own identifiers
  drops the reserved prefix where one remains (the hidden module, the names a taken name kept reserved), except the
  handle `__TYPEKIN`, which other expansions name and which therefore never changes spelling. A keyword or a name taken
  in the declaration can use a single leading underscore. The setting covers the entire declaration, including embedded
  generators, but never rewrites interpolated caller tokens. Names in the surrounding module are not all knowable at
  expansion, so this mode trades collision resistance for readability. Leave it off by default.

- **Rejected keys are a table, reported at the key.** `parse_inner` reads every `key = value` list at a `Site` (`Root`,
  `FixedOverlay`, `Nested`, `Packed`, `Text`, `Refine`). `REJECTIONS` holds `(Site, Key, message)` rows, and
  `rejection(site, key)` is asked before the family sees the key, so a key a site rules out is reported at the key, not
  at the call site or the value:

  ``` text
  error: unsafe_code belongs on the bitflag root, not in integral = [..]
  ```

  A key the family does not take is named by the site where that is clearer (`` `packed` does not support `KEY` ``,
  `` `refine = [..]` takes `domain` and `valid`, not `KEY` ``) and is an unknown attribute elsewhere.

- **Operations, forwards and overlays are rows.** `OpSpec` rows in `OPS` (the operators), `CoreFwd` rows in the integer
  group tables (`CORE_BITS`, …, `CORE_STRICT`), `CORE_FLOAT`, `FLOAT_MATH`, `CORE_ASCII` (every generated function that
  calls the primitive function of its own name, shared by the integral and float forwards, the runtime's primitive
  layer, and `domain` typing), and one `OverlaySpec` per overlay in `OVERLAYS`. How a row becomes generated code (slots,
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

  - a flag: a variant and its `FlagRow` (a user flag, or a preset flag the overlays set), plus the category lists it
    belongs to (`RESTRICTED_OPERATORS`, `INT_ONLY_FLAGS`, …);
  - a constness group: a `Konsts` variant and its `KonstRow`;
  - a wrapper-wide key: a `Key` row, a `WrapperWide` field with its `parse_attr` arm, and a `REJECTIONS` row for each
    site that must reject it;
  - an operator: an `OpSpec` row in `OPS`, its `IntegralFlag::of_op` arm, and its preset flag and `Konsts` variants;
  - an integral or float forward: a `CoreFwd` row, not a new `quote!` block;
  - an overlay: a `OverlayKind` variant with its name and its `OverlaySpec` row;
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
- **Rustdoc of the fixed-overlay macros and `float`** refers to `integral`'s configuration and names only the
  differences ("it takes the item and every configuration argument of \[`integral`\] except `overlay`").
- **Parameter naming:** generated and internal method parameters are named `that`, not `other` (the user's request; no
  reason recorded).
- **Refactors leave the output alone.** A refactor keeps the set of generated items and the tokens inside each item
  unchanged, compared with `expandem` over every `src/ztests/e2e` file with a typekin attribute, order-insensitively and
  ignoring trailing commas and spacing. An intended output change is its own decision.
- **Validation is written once where its copies cost.** A validated integral or float wrapper's carrier has one private
  `#[inline(always)]` `is_valid(raw) -> bool` (names table; until 2026-12-15 `__is_valid` on the type), `const` wherever
  a const item may run validation. Checks that never run in release builds (the `debug_assert!`s of `proven`, `within`,
  `rescaled`, and the clamping constructors) and checks that run only in constant evaluation (`within_table()`, the
  `Within` proofs' table tier, ADR 0026) call it. Checks that run in release builds (`try_make`, the `or_panic` family,
  `FromStr`, `map`, `within_read`, the bitflag root's nested validation) repeat the condition while it has at most 128
  tokens (`zz_lib::inlines_validation`, decided once per wrapper) and call `is_valid` above that: a bool-returning call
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
- **Every generated name reserved with `__`, released only where no glob reached** (the rule until 2026-12-15: `__Make`,
  `__Seal`, `__AddRhs`, `__Token`, `__{Type}Storage`, `__T`, `'__de`, and bindings released per scope as
  `zz_hide::Imports` allowed). The prefix guarded names against the glob imports that let caller names into the module
  (ADR 0013). With those gone it guarded nothing inside the module, and it was what users read in every diagnostic about
  generated code (`the trait bound u64: __Make is not satisfied`).
- **Private helpers as inherent items of the type, in three spellings** (`_or_panic`, `_or_err`, `_try_make`, `_make`,
  `_make_proven`, `_result_or_panic`, `_proven`, `_within`, `_rescaled`, `_typekin_{n}`; `__is_valid`, `__within_check`;
  `__typekin_check`, `__typekin_literal`, `__typekin_packed_valid`, `__typekin_lit_<hash>`;
  `__TYPEKIN_WITHIN_PROOF_{n}`, `__TYPEKIN_IMPLIED_{n}`, `__TYPEKIN_LAYOUT_ASSERT`, …). The design until 2026-12-15.
  Private visibility does not keep an inherent item out of the caller's way: the caller's own inherent item of the name
  anywhere in the crate is E0592 (`impl Plain { fn _or_panic(..) }` failed), and three spellings for one role said
  nothing a reader could rely on.
- **One `__`-prefixed spelling for helpers on the type** (`__or_panic`, `__proven`, `__check`, …). Considered first in
  the change above; it unifies the spelling but keeps every helper in the type's crate-wide namespace.
- **Private helpers as free items of the hidden module** (`const fn or_panic(raw) -> Port`). Free constants cannot be
  generic, and generic targets need generic proof constants (`WITHIN_PROOF_{n}` forced where a conversion is
  instantiated); helpers would then live in two places.
- **A private trait per expansion carrying the helpers** (`impl PortHelpers for Port`), so that `Self` keeps meaning the
  type in their bodies. Trait methods are not `const` on stable, and a call through `Self::name` would resolve to a
  caller's inherent item of the name first.
- **Rewriting the release rule to tell helpers from bindings by role** (once helpers would have been `__or_panic`, the
  `__lowercase` spelling could no longer mark a binding). Not needed: helpers on the carrier carry no prefix, so a
  `__lowercase` template identifier still means a binding.
- **Carrier methods behind a `__TYPEKIN` handle on every type as the cross-expansion interface** (2026-12-15 until
  2026-12-17). One hidden item on every type, colliding with a caller item of that name, untyped per-method data, and
  trust needing a reader-side annotation (ADR 0026). The `Kin` traits of `typekin-proof` replace it; the handle stays
  only for the C1 fallback.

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
