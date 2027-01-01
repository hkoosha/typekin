---
type: domain
title: "Expansion modes and facet traits"
description: "Stable facet, nightly facet and inline placement, dispatch and per-family overrides."
sources:
  - resource: "typekin facade exports, facet traits, renderer and macro placement decisions; ADRs 0038 and 0041"
---
# Expansion modes and facet traits

## Mode selection and placement

- Every integral, float, text, bitflag, and packed declaration expands in one of three modes (ADR 0041), type-wide
  (bitflag: on the root, forwarded to the value type; a packed core embeds it), selected without a new key:
  - **facet, stable const** (the default): implements the traits of `typekin-facet` at `::typekin::facet` and
    forwards to them only where that costs no stable constness: every function `const` on stable
    in the inline expansion stays inherent and inline (its `Placement` stays `Inline`);
  - **facet, nightly** (`typekin`'s feature `nightly`, with `konst = true` beside the facet crate): `const` facet traits
    (`Konsts::Facet`), keeping a constant call inherent when the shared trait cannot express it;
  - **inline** (`without = external`): the inline expansion, naming no `typekin-facet` item.
- The feature `nightly` counts for the whole build (ADR 0041), so it moves every `konst = true` facet declaration to
  the nightly mode; `konst = false` stays in the stable one. No other Cargo feature selects a mode: `facet` only makes
  the traits available. The overlay `unsafe` never changes the mode. A `typekin-macro` feature mirroring `typekin/facet` may only
  improve the diagnostic when the facet crate is missing.
- Every mode depends on `typekin-proof` (associated constants and `const fn`s that run at compile time; only the
  functions in `internal::hot` run in the binary, which `test_hot_slow` checks), so every mode publishes domains and
  supports every proof: closure proofs, friends, packed typekin-type fields. Generated code always names
  `::typekin::proof`, so types of different modes prove each other.
  The dependency name is `typekin`; the declaration cannot select the proof implementation. Inline mode means no
  facet forwards, operator dispatch, facet friend protocol, or `Typekin` trait; their inline versions stay, and the
  mode needs only `typekin-macro` and `typekin-proof` (`typekin` with `default-features = false`).
- Placement is decided once per row, slot, and counter (`Maker::forward_placement`, `slot_plan`, `counter_placement`,
  and the `facet_forwards`/`facet_counter`/`facet_map`/`facet_conversions` predicates in `numeric/cfg.rs`), by mode: the default
  moves only what is non-const anyway or has no inline form worth keeping. Nightly uses const traits where they
  preserve the selected calls. Inline moves nothing. The rules below apply where a function moves to a facet.

## Prelude, construction and forwarding

- `typekin::prelude` re-exports the facet prelude (with `facet`) and the three `Kin` traits; examples and docs lead with
  `use typekin::prelude::*;`. Import `typekin::facet::Typekin` explicitly when needed: exporting it in the prelude would
  make the consuming trait method `raw(self)` win over an owned text's borrowing `raw(&self)`.
- The base trait `Typekin` (`Raw`, `Error`, the `FAILURE_*` message constants, `try_construct`, `raw`) mirrors
  `try_make` and `raw`; `Construct` exists only where `make` does. Impls write their bodies from the storage (the shared
  `try_make_body` and `make_body`), never by calling the public functions. The inherent constructors and `raw` keep
  the constness supported by the declaration, not a weaker level imposed by the trait.
- Everything the facet crate needs from a type is a public, documented trait item: never `#[doc(hidden)]` or a name that
  pretends to be internal.
- `Konsts::Facet` (nightly-only, on in the nightly mode) emits `const impl`; the facet crate declares `const trait`s under its
  `nightly` feature, which `typekin`'s forwards to. Stable rejects `const trait` even where a `cfg` removes it, so the
  facet holds each trait in `gen_stable.rs` and `gen_nightly.rs` and loads one. A group the facet crate provides is
  as `const` as its impls.
- In a facet mode, a moved function's inherent form is not emitted; its facet trait (`TryMap`, `Map`, `CoreBits` and
  the other typekin-type row traits of `facet::rows::ROW_TRAITS`, `TryIntoPrim`, `Counter`) is implemented instead, with an
  empty impl unless a body depends on the domain (a closed row, a lossless target, a `successor_closed` counter
  overrides with its inline body). The facet crate builds only through `try_construct` and panics only through
  `facet::fail(Self::FAILURE_*)`, so what it cannot express stays inline: the forwards and counter under `checked`
  (`Cfg::facet_forwards`, `facet_counter`).

## Friend and operator dispatch

- In a facet mode, the friend protocol is the facet crate's (`Seal`, `TryMake`, `Make`, `Math`, `Bit`, `Rel`, `Within`,
  `Rescale`), each `<W, Token>` with the item's `Token`, a `pub` zero-sized type in its `const _` scope that nothing
  outside can name (a bitflag root has its own, `FlagToken`): the expansion declares no protocol trait, implements the
  facet's for each friend, and `of`/`try_of` bound on `facet::Make`/`facet::TryMake` (integral, float, bitflag values,
  text). Each declared friend writes `TryMake` in full, `Rejection` and `try_make`, because stable Rust has no default
  for an associated type. Only `Make` has a validating default, so its impl is empty unless construction differs: a
  friend's implied checks, a value that may not fit, a text friend's `make` message.
  Do not treat the unnameable token as proof that a caller is an authorized operand: a downstream local type can
  implement a public protocol generically over tokens. Keep operator eligibility local and default construction
  validating. Restrict proof-based overrides to the concrete operands the proof covers.
- In a facet mode, operators dispatch through the facet crate: the type implements `Aspects` (`Arith`: `Primitive`,
  `Wrapping`, `Sequential`, `Saturating`, `Float`; `Level`: `Panics` or `Reports` with `Reported`; `Produce`:
  `Validated`, `RawResult`, or a generated `Producer`) and `Saturation`, and each slot is an empty `{Op}Slot<R, Token>`
  marker, whose one facet impl of `{Op}Rhs<R, Token>` holds the body; `Unary<Token>` and `Shift<Token>` take the unary
  operators and shifts. A slot whose body the domain decides (`make_proven`, `check_free`, U3) overrides `{Op}Rhs` with the
  inline body, once per declared friend type, never over a parameter (it would overlap the facet crate's impl, E0119); a
  domain-decided unary or shift keeps its inline impl. A saturating clamp into a validated `Self` is such a proof. A
  `checked` type with a named error also overrides its binary slots to build that error directly. A `saturating` type
  under `checked` keeps its operators inline. The `core::ops` impls and their assignments stay generated; checked
  methods on facet slots come from the prelude. `asm_case_facet_ops.rs` pins their cost.
  For ordinary primitive arithmetic, dispatch through Rust's operator trait. A concrete operation compiled in
  the facet crate can retain that crate's overflow settings after inlining. Check with opposite overflow settings
  in the facet and consumer crates (ADR 0009).
- `total_float` uses `total_cmp` inline in all modes because `Compare` provides primitive partial order. Otherwise,
  in a facet mode, every `PartialOrd` impl that is not derived (each `Rel` friend's, the primitive's on the left, a
  same type that does not derive) keeps only `partial_cmp`, which forwards in one call to the facet crate's `Compare<Token>`
  (ADR 0038), with core's default `lt`, `le`, `gt`, and `ge`; a float's write all five on AArch64 and ARM
  (`impls::explicit_float_order`). Under `without = external` those impls write all five everywhere.

## Family-specific traits

- The proof engines are not part of the facet crate: every mode calls them in `typekin-proof`, and no expansion carries
  their text.
- A row trait (`facet::rows::ROW_TRAITS`) has a gate and a provider: a typekin type implements a gated trait only where its gate
  holds (`CoreFloatUnordered` without `Ord`, `FloatMathStd` under `math = std`), and float math needs the facet crate's
  `std` feature on stable (`facet_std`) or its `nightly` module, which reads `::core::fNN::math`.
- Text of every owner implements `Text` (its field as `as_str`; no facet feature), and a `String` text also
  `TextString` (its field as `as_string`) and `TextEdit` from the facet crate's `alloc` feature (`facet_alloc`);
  `try_construct` is `try_make`'s body, so the edits validate as the inline ones do (appends through
  `try_construct_appended`, overridden where the inline appends check only what they append). `Konsts::Facet` is off for
  owners whose reads or destructor are not `const` (`Box<str>`, `Arc<str>`).
- A bitflag enum implements `FlagEnum` (its `name`, `items`, `from_name`, and `raw`, moved from its inherent functions,
  and its Serde failure messages) and its value type `FlagSet`, with the text grammar and iterators in `facet::flags`. The
  variant constants, the root's `core::ops` impls, and the literal macro stay generated; the root's friend protocol is
  the facet crate's, under its own token. The value type has no float conversions, so it keeps its own `try_into_*` and
  implements no `TryIntoPrim` (`Cfg::facet_conversions`).
- A packed record's numeric core implements `Typekin` in facet modes (`packed::maker::FORWARDED` passes `external`
  into the embedded core); everything packed-specific stays generated.
- With `serde`, the Serde impls of a facet-mode type forward to `facet::serde` (the facet crate's `serde` feature,
  `facet_serde`, which the consumer enables beside its own `serde`); a text's `Deserialize` stays generated.

Change [renderer inputs](sources.md#facet-generation), not generated modules. Follow [assembly verification](../governance/assembly.md) for erasure claims.
