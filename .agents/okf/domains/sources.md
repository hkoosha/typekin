---
type: domain
title: "Macro sources"
description: "Find the parser, emitter, shared table, proof engine or consumer test."
sources:
  - resource: "typekin macro crate module tree, facet renderer and test registrations"
---

## Macro sources

Paths beginning with `src/` are relative to `typekin-macro/`. See the [workspace map](project.md) for other crates and
[implementation rules](../governance/architecture.md) for adding or moving code.

### Family entry points

- `src/lib.rs`: proc-macro entry points only; the helpers they call live in `typ/float/maker.rs` (`expand_float`),
  `typ/numeric/overlay.rs` (`overlaid_numeric`), `zmachinery/hide.rs` (`expand_hideable`), and `zmachinery/runner.rs`
  (`expand`).
- `src/typ/bitflag/`, `src/typ/float/`, `src/typ/numeric/`, `src/typ/packed/`, `src/typ/text/`, and `src/typing/`:
  parsing and emission for each macro family.
- `src/typ/bitflag/`: `maker.rs` holds the bitflag entry (`ekran`) and its emitter (`Maker`); `cfg.rs` its configuration
  (`Cfg`, `BitflagName`, `BitFlag`); `methods.rs` (the value type's methods, the flag text grammar, and the iterators)
  serves bitflag and the facet crate's `FlagSet` and `facet::flags` the way `src/typ/text/methods.rs` serves text and
  the facet crate's text traits.
- `src/typ/float/`: what only the float kinds (`ieee_float`, `total_float`, `normalized_float`) use; their types otherwise
  run through the numeric core. `maker.rs` holds the float-only `impl Maker` emitters (the float bounds, domain-decided
  queries, exponent formatting, `Sum`/`Product`, `make_clamped`, the non-NaN `float_cmp`), the targets of written-out
  `PartialOrd` (`explicit_float_order`), and the unsupported float names; `cfg.rs` the float-only `impl Cfg` items: the
  entry parsers (`parse_ieee_float`, `parse_total_float`, `parse_normalized_float`) and the float defaults, totality, and
  zero checks of resolution. Float domain analysis stays shared in `src/domain/float.rs`.
- `src/typ/numeric/`: `maker.rs` holds the numeric entry, shared by the integer and float macros (`ekran`, `ekran_with`) and the emitter orchestration,
  `target.rs` the target model (`NumericTarget`: generics, markers, and `Self`); its siblings hold the rest: `cfg.rs` (configuration, the type-wide settings `TypeWide`,
  resolution, the slot builder, and `translate`), `flags.rs` (`NumericFlag` with its `FlagRow` table and `NumericName`
  with its names table), `storage.rs` (the value field's storage: `Base`, `Niche`, `StoragePlan`, the one path that
  reads or writes it, and the `impl Cfg` methods that settle it), `compute.rs` (`Maker::compute`: the one writer of an
  operation's computation), `friend.rs` (friend protocol and operator dispatch), `impls.rs` (trait and operator impls),
  `items.rs` (inherent items), `forward.rs` (the emitter of the `core` forwards, integer and float, from their rows),
  `proof.rs` (closure-proof use and `prove`), `error.rs` (the error types of `error = Name`), `publish.rs` (the domain
  each type publishes for its friends), `friend_proofs.rs` (the checks of `Within` friends), `rescale.rs` (`Rescale`
  friends; their map and hull check are `typekin-proof`'s `rescale` engine), `overlay.rs` (the overlay table
  `OverlayKind` and `OVERLAYS`), `produce.rs` (operator outputs, `produce = ...`), and `cast.rs` (the bodies of the
  fallible `try_into_*` conversions: round trip, sign, `2^bits` bounds per pointer width; the integer-backed types and
  the facet's `TryIntoPrim` share them).
- `src/typ/text/`: `maker.rs` holds the text entry (`ekran`) and its emitter (`TextMaker`); `cfg.rs` its configuration
  (`TextFlag`, callbacks, `TextValidation`, `Cfg`, `TextName`); `constraints.rs` its declarative constraints (their
  parsing, character sets, and emitted scan); `owner.rs` its owners, `TextOwner`, with every capability that differs
  between them; and `methods.rs` its methods as one table (`TextSite`), in groups (`TextGroup`: every owner's reads, a
  `String`'s reads, its edits): the inline forwards and the facet crate's `Text`, `TextString`, and `TextEdit` defaults
  are instances of it.
- `src/typ/packed/maker.rs`: the packed record: field windows, the `{Type}Values` struct and accessors, the validation
  callback it hands `numeric::maker::ekran_with`, and the fit and `non_zero` proofs.
- `src/typing/`: `friendship.rs` holds the `friend` macro; `marker_tree.rs` standalone and embedded marker-tree
  generation.

### Shared machinery

- `src/zmachinery/`: the shared machinery: one module each, and the facet crate's `facet/` (its `mod.rs` only
  declares them).
- `src/zmachinery/runner.rs`: shared parsing, diagnostic, and macro-runner helpers.
- `src/zmachinery/forward.rs`: the `core` forwards as rows (`CoreFwd`; the tables `CORE_BITS`, `CORE_BYTES`,
  `CORE_MATH`, `CORE_WRAPPING`, `CORE_SATURATING`, `CORE_OVERFLOWING`, `CORE_STRICT` (the integer groups, `INT_TABLES`),
  `CORE_FLOAT`, `FLOAT_MATH`, and `CORE_ASCII`): every generated function that calls the primitive function of its own
  name. The forward emitter and the facet crate's primitive layer build the functions from them, and `domain` typing
  reads which functions an expression may apply.
- `src/zmachinery/flags.rs`: typed `with`/`without` flags: the `Flag` trait each family's hand-written flag enum
  implements with its `FlagRow` table, the `Flags` bitset, and the per-level `FlagSettings`.
- `src/zmachinery/names.rs`: generated-name tables: the `NameKey` trait each family's key enum implements, the names
  a user chose (`Names`), the defaults with their spans (`ResolvedNames`), and the check that a chosen name is free
  beside its type (`ItemName`, `check_beside`).
- `src/zmachinery/lib.rs`: shared name tables (`Named`, `parse_choice`), validation and construction emission
  (`Validation`, `Check`, `OnInvalid`, `unwrap_or_panic`), constness (`Konst`, `Konsts`), list parsing (`Key`,
  `parse_inner`, and the `Site` table of the keys a site rejects), item-shape, item-attribute (`check_attributes`,
  `take_derive`), `repr`, and generated-function form (`Form`) helpers.
- `src/zmachinery/friend.rs`: the friend capability model (`Friend`, `Capability`), which integral, float, bitflag,
  text, and standalone `friend` share, and protocol emission (`Protocol`, `emit_protocol`), which integral and float
  (`numeric/friend.rs`) and bitflag call.
- `src/zmachinery/values.rs`: primitive integer and float (`N`, `F`, `Num`), pointer width (`Width`, `IntTy`,
  `by_width`, `pointer_width_cfg`), interval-set (`IntervalSet`), operator (`Op`, `OpSpec`, `OPS`), and function-name
  (`FnName`) metadata.
- `src/zmachinery/hide.rs`: hiding (`HideIn`), how far the caller's names reach into the module (`Imports`,
  `callback`) and the release of generated bindings where they do not (`Envelope::emission`), path re-anchoring, and
  module wrapping.
- `src/zmachinery/quote.rs`: typekin's copy of `quote!`, which writes each generated binding with its final name.
- `src/zmachinery/lit.rs`: the per-type literal macro (`Port` → `port!`): naming, export shape, guard, and arms.

### Facet generation

- `src/zmachinery/facet/`: the shared traits for facet modes (ADR 0038, ADR 0041). `base.rs` holds its path (`Facet`),
  the failure kinds whose `FAILURE_*` constants `Typekin` holds (`FACET_FAILURES`), the base trait impl every family
  shares (`BaseParts`), and the domain's extremes (`DomainConsts`), from which the published domain's `with_extremes` is
  written; `rows.rs` places each forward row in one primitive trait and its type trait (`ROW_TRAITS`). `render/`,
  test-only, renders `typekin-facet/src/zz_gen_*.rs` from typekin's tables: `traits.rs` (the trait modules and the
  `FAILURE_*` constants), `ops.rs` (the friend protocol traits, the operator aspects, `{Op}Rhs` and `{Op}Slot`, `Unary`,
  and `Shift`), `num.rs` (the primitive layer `typekin::facet::num`), `wrap.rs` (the typekin-type traits: `CoreBits`, …,
  `TryIntoPrim`, `Counter`, `Text`, `TextString`, `TextEdit`), `flags.rs` (`FlagEnum`, `FlagSet`, `facet::flags`), and
  `serde.rs` (`facet::serde`); the unit test `src/ztests/unit/t_facet_gen.rs` only compares and fails when they are
  stale, and `just facet-gen` (`xscript/facet_gen.sh`) renders them in a disposable copy of the workspace, builds and
  checks the staged set there, and only then copies the changed files in, so a failed run leaves them untouched. Never
  edit the generated modules by hand.

### Domain analysis

- `src/domain/`: the `domain` expression language. `syntax.rs` holds its grammar, syntax, and parser; `int.rs` types,
  folds per pointer width, normalizes, evaluates, and emits integer domains; `float.rs` types, normalizes, probes, and
  emits float domains; `int_closure.rs` proves operations closed over integer interval domains (closure proofs); `int_form.rs`
  reduces integer domains to residue-class forms for `Within` proofs, whose subset check and enumeration engine live in
  `typekin-proof` (`int_within` and `closure`).

### Test targets

- `src/ztests/unit`: unit tests of what the public surface cannot show (diagnostics, crate-private analysis, and token
  details; see [validation](../governance/testing.md)).
- `src/ztests/e2e`: the `e2e` integration-test target (`Cargo.toml` `[[test]]`, root `src/ztests/e2e/main.rs`) and the
  default home for tests; it uses typekin as a downstream crate does. It contains downstream behavior, allocation,
  compile-time absence, fixture-crate (compile-fail, `no_std`, cross-crate, 32-bit, Miri), and assembly tests in
  `test_*.rs`, their fixtures in the matching `fx_*.rs`, the assembly fixture crate's `asm_case_*.rs` modules, and the
  shared helpers in `src/ztests/e2e/machinery/` (`asserts.rs`, `absent.rs`, `alloc.rs`, `fixture.rs`, `asm.rs`, …).
