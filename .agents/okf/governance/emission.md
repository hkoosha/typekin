---
type: governance
title: "Macro emission"
description: "Typed names, extension points, generated item order, attributes, hygiene and cost."
sources:
  - resource: "typekin macro family emitters, machinery tables, scope lints and ADR 0001"
---
# Macro emission

## Typed names and single owners

- Keep emitted names and ordering deterministic. Use the existing primitive metadata and naming helpers rather than
  duplicating type tables.
- Names are types, not strings. Strongly prefer an enum for a family of names that logic compares, matches, stores, or
  looks up: function names (`FnName`), flags (`NumericFlag`, `TextFlag`, `BitFlag`, each implementing `Flag`),
  constness groups (`Konsts`), capabilities (`Capability`), overlays (`OverlayKind`), attribute keys (`Key`), primitive
  types (`N`, `F`), and operators. Its text lives in one row table and nowhere else: `Named::TABLE` rows of
  `(variant, text)` with the default `name()` and `of()` (`machinery::lib::Named`; callers import the trait), `FlagRow`
  rows for a flag enum (name and default), `KonstRow` rows for `Konsts` (`stable` or `nightly`). Each table
  keeps one compile-time assertion that row `i` holds variant `i`, so a new name is a variant plus its row. Convert user
  input with `of()` (a single-word value: `parse_choice`) once at the parse boundary and work with the enum afterwards;
  never compare an `Ident`'s `to_string()` or a `&str` against a literal in logic. A lone name used in one or two places
  is a module-level `const`, not an enum. Text stays inline only for diagnostics, docs, `Debug` output, tokens inside
  `quote!`, an identifier emitted at a single place, Rust syntax checks (`self`, `super`, `crate`, `Self`), and data
  tables that are themselves the single boundary table (`machinery::lit`'s keyword lists).
- Every concept has one owner: a table row, an enum with one name table, or one emitter (ADR 0001). Emitters iterate the
  tables; never add a per-site list or order array beside one. To add
  - a flag: a variant and its `FlagRow` (overlay-only where only overlays decide it, with its say in each `OverlaySpec`
    row), plus the category lists it belongs to (`RESTRICTED_OPERATORS`, `INT_ONLY_FLAGS`, …);
  - a constness group: a `Konsts` variant and its `KonstRow`;
  - a type-wide key: a `Key` row, a `TypeWide` field with its `parse_attr` arm, and a `REJECTIONS` row for each
    site that does not use it or does not let it be chosen there (a rejection is reported at the key);
  - an operator: an `OpSpec` row in `OPS`, its `NumericFlag::of_op` arm, and its flag and `Konsts` variants;
  - an integral or float forward: a `CoreFwd` row, not a new `quote!` block;
  - an overlay: a `OverlayKind` variant with its name and `OverlaySpec` rows;
  - a storage kind: a `Storage` variant, its overlay (a `stored(..)` row), and a `Base` arm of `StoragePlan`, the only
    path that reads or writes the value field;
  - a constructor: a call of `Maker::construction` (`Validation::construct`) with its `Check` and `OnInvalid`, not a
    hand-written check.

## Generated names

- Generated names come from the family's names table (`machinery::names`; key enums `NumericName`, `BitflagName`,
  `TextName`, `FriendsName`): an emitter that spells a generated public name, or one a user can choose, writes `let seal
  = names.get(NumericName::SealTrait);` rather than `format_ident!`. The table keeps the defaults and their spans, and
  no logic compares a generated name; decisions use the key, except `machinery::names::check_beside`, which
  `Envelope::export` (and standalone `friend`'s `seal`) runs: a name a user chose (`error = Name`, `value_name`, `seal`) that names
  the type, another item beside it, or another chosen name, or that starts with `__`, is an error at the key. A name
  generated code introduces inside the [hidden module](../domains/hiding.md) has no prefix. A binding (`value`, no `@
  _`) and the carrier's items are written plainly in the template: no caller name in the module starts with a lowercase
  letter. Generic parameters (`T`, `'de`), the `const _` scopes' traits and tokens (`Make`, `Seal`, `{Op}Rhs`,
  `Token`), and module-level helpers (`{Type}Storage`) are interpolated, never written in the template: the names table
  or `machinery::names::generated("__T")` drops the `__` unless the item, its generic parameters, a chosen name, or a
  name beside the type is called that. Code outside a hidden module (`tree`, `friend`) and names a caller's code can
  meet keep `__`: the hidden module, `__TYPEKIN`, `__{Type}Literal`, and the literal macro's export and arms (whose
  bindings stay `__value @ _`). `Self` names the type wherever the scope allows, and primitives are written
  `::core::primitive::u8` (the `ToTokens` of `N`, `F`, `Num`), never bare, except inside `#[repr(..)]`.

## Orchestration and ordering

- Every macro emits the annotated item first; every generated module, type, trait, impl, function, macro, constant, and
  re-export follows it. In the hidden expansion, the private module comes first and the item is its first item.
- Follow the family-local entry-point shape: parse configuration and item, validate them, and emit the item and
  generated code through existing machinery. Integral may rewrite storage and append marker fields.
  Check related forms against the same resolved operation, including implicit construction through parsing. Review
  differences between local and shared bodies for diagnostics, layout, constness and cost. Sharing a generation rule
  does not require a runtime helper: an extra call can change optimized code even for a short condition.
- An emitter is a `&self` method that returns one generated trait or impl group, with its flag check as an early return.
  The orchestrators (numeric's `ekran` with its sections `ekran_declarations`, `ekran_items`, and `ekran_impls`; text's
  and bitflag's `ekran`) are section lists: after the annotated item come declarations, protocol traits, inherent items,
  and trait impls. Inside a section the order follows the tables: rows in table order (`OPS`, the forward rows), each
  row's slots in slot order (same type, then friends or the raw amount), and each slot's forms in form order (regular,
  then assignment). That order is deterministic but not part of the public output; only "the annotated item comes first"
  is promised. Keep logic functions under about 100 lines; only data tables and single straight `quote!` impls
  (`ekran_iter`) are longer.

## Attributes, lints and core paths

- Continue using `#[inline(always)]` on small generated forwarding and conversion paths where the existing generators
  do. `#[track_caller]` and `#[must_use]` follow one rule (`machinery::lib::FnAttrs`), never a per-function choice:
  `#[track_caller]` on every generated function and trait method whose body can panic (validation that panics, rustc's
  own checks, the `NonZero` zero test; transitively over generated callers, a proof's `debug_assert!` excluded), except
  `Sum`/`Product`, which only `core` calls, so the location would name `core`; and `#[must_use]` on every inherent
  function that returns a value whose type is not itself `#[must_use]` (`Result`, `impl Iterator`).
- In `typekin-proof`, which is written by hand, every function whose only effect is its result is `#[must_use]`, private
  ones included, unless its return type already is. Put it on a verdict type (`Verdict`, `FloatVerdict`), not on the
  functions that return one: a verdict nobody reads is a proof that silently passes. Clippy's `must_use_candidate` is on
  for the whole workspace, but it sees public functions only and not all of them.
- Generated code is clippy-clean in the consumer's crate. A lint that a deliberate generated shape triggers
  (`__name @ _` bindings, explicit bound comparisons, `let ... else` in `const fn`, the caller's generics repeated as
  written) is a `machinery::lib::ScopeLint` allowed on the type's lint scope; a generated item outside that scope
  (manual `Copy`/`Clone`, the literal macro's arms and anchor) carries the allows it needs itself. `cargo clippy
  --all-targets` over the `e2e` fixtures is the check; each `_exp.rs` expansion carries a header from `just expand`
  allowing the lints clippy exempts macro output from.
- Use `::core` in generated code where possible, also for prelude names and `derive` (`machinery::lib::derive_attr`),
  which callers can shadow (`fx_shadowed_prelude.rs`). Text chooses `::std` by default and `::alloc` with `std = false`;
  the latter must remain usable in a `no_std` consumer with `extern crate alloc` and an unqualified `String` in scope.

See [module boundaries](architecture.md), [typekin types](../domains/backed-types.md), [hiding](../domains/hiding.md) and the [operator stages](../domains/operators.md#five-stages-and-placement). For a comparison of expansions follow [generated code inspection](../recipes/inspect-generated.md).
