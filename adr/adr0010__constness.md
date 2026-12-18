# ADR 0010: Constness (`konst`) and the `nightly` flag

- Status: Accepted (implemented); the 2026-12-17 revision (constness per expansion mode): Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-10; 2026-12-17: constness per expansion mode, ADR 0041)
- Related: `typekin-macros/src/zmachinery/zz_lib.rs` (`Konst`, `Konst::enables`, `Konst::read_skips`, `Konsts`,
  `KonstRow`), `typekin-macros/src/zmachinery/zz_forward.rs` (`Gate::Nightly`), `typekin-macros/src/integral/cfg.rs`
  (`Cfg::konst_for`, `konst_validating`, `konst_friendship`, `helper_konst`, `lit_macro`, `WrapperWide::embed`,
  `settle_nightly`, `settle_step`), `typekin-macros/src/integral/flags.rs` (`IntegralFlag::Nightly`),
  `typekin-macros/src/integral/storage.rs` (`settle_pattern_storage`), `typekin-macros/src/integral/overlay.rs`
  (`OverlayKind::Step`), `typekin-macros/src/integral/impls.rs` (`make_range`), `typekin-macros/src/domain/float.rs`
  (`MathProvider`), `typekin-macros/src/integral/forward.rs`, `typekin-macros/src/text/cfg.rs` (`read_skips`),
  `typekin-macros/src/text/maker.rs` (`validating_konst`), `typekin-macros/src/text/owner.rs` (`TextOwner::allows`),
  `typekin-macros/src/packed.rs`, `typekin-macros/src/bitflag.rs`, `Cargo.toml` (`rust-version`), `PHILOSOPHY.md`
  ("Constness Is Public API"), `typekin-macros/examples/my_u32_non_const.rs`,
  `typekin-macros/examples/my_u32_stable_const.rs`, `typekin-macros/src/ztests/e2e/test_konst_read.rs`; ADR 0004, ADR
  0006, ADR 0012, ADR 0014, ADR 0018, ADR 0019, ADR 0020, ADR 0021, ADR 0026, ADR 0028, ADR 0029, ADR 0030, ADR 0031,
  ADR 0033, ADR 0034, ADR 0038, ADR 0041

## Context

Generated items can be `const`, but what may be `const` depends on the toolchain: some operations are stable-const,
others need nightly const traits (`[const] FnOnce`, `Destruct`). Callers differ in what they need: a validator that is
not a `const fn`, a nightly-only crate, or a stable library. Constness is public API, so typekin must not change it
behind the caller's back: "Stable and nightly capabilities must not be conflated, and enabling an unrelated feature must
not silently require a new nightly gate" (PHILOSOPHY.md).

Besides constness, some output only a nightly toolchain compiles: `core::iter::Step` (`step_trait`), pattern types
(`pattern_types`), and the float math in `::core::fNN::math` (`core_float_math`). A caller may want these without
nightly constness, or nightly constness without them.

## Decision

### One setting

- `konst = none | read | stable | nightly` is the only constness setting. Omitted, it is `stable`, on every toolchain;
  no Cargo feature changes it. `with`/`without` take no `konst_*` names: such a name is an unknown flag in every family.
- Integral, float, the fixed-overlay entry points, `text`, `bitflag`, and `packed` take it.
- Internally each generated item belongs to a constness group (`zz_lib::Konsts`; comments name a group `konst_{name}`,
  which is not syntax). Its `KonstRow` says whether `stable` enables it, and `Konst::enables` decides:
  - `none` makes no group `const`;
  - `stable` makes the groups stable Rust allows `const`: `core_float`, the integer forwards (`core_bits`, …),
    `text_access`, `try_make`, `value`;
  - `nightly` makes every group `const`;
  - `read` enables what `stable` does, except functions that call code the user wrote (below).
- `Konsts` is an enum of groups, not two classes (stable or not): operator rows use the groups (`Math`, `Bit`) beyond
  constness, and the text owner and facet rules refine single groups.

### `read`

- `read` sits between `none` and `stable`: a callback need not be a `const fn`, and the reads stay `const`. A `Konst`
  value decides it (`Konst::read_skips(has_callbacks)`), not a `Konsts` group: the groups mix reads and validating
  functions (`value` holds `precedes` and `next`, the integer forwards both `count_ones` and `abs`).
- Code the user wrote is the `valid` callbacks (`refine`'s included, ADR 0006), and for text also `parsed`'s `FromStr`
  (ADR 0033). Without any, `read` equals `stable`, whatever the domain: typekin's own validation is const code.
- With callbacks, these lose `const`: `try_make` and `is_valid`, `within_read`, `next` and its relatives, the `core_*`
  forwards whose result may fail validation, the private validating helpers, and the literal macros. `raw()`,
  `into_inner`, the read forwards (`count_ones`, `leading_zeros`, `is_sign_negative`, …), `precedes`, `make_clamped`,
  `message()`, and the published constants keep it.
- Where `read` cannot keep anything `const`, the family rejects it: `packed`, whose every accessor validates through the
  fields' `try_make` (ADR 0029), and a bitflag root beside nested callbacks, whose flags are constants validated by them
  (ADR 0028). A `&'static str` text accepts `parsed` under `read` or `none`, not `stable` (ADR 0031).

### Constness follows the configuration

- Typekin never drops `const` because of what validation calls, and adds no "not const" error of its own: it emits what
  was configured, and rustc reports a non-const call. `read` decides by whether there are callbacks, never by what they
  are.
- The validating helper `_or_panic` is `const` only when a const item consumes it (`konst = nightly`, `next`, or
  bitflag's named values) or there is no validation (`helper_konst`). Unvalidated helpers stay `const`, and so do
  unvalidated `make` and `try_make`, which call `_or_panic` directly rather than through the `Make` friend.
- What typekin itself rules out still holds under every level:
  - a text owner turns off what it cannot make `const` (`TextOwner::allows`, ADR 0031);
  - a group the facet crate provides follows its trait impls: `const impl` of the facet traits (`konst_facet`) is on under
    `nightly` only (ADR 0038);
  - friendship is `const` exactly when every nightly group is (`konst_friendship` is `konst = nightly`).
- `map`/`try_map` are `const` only under `nightly`: a const `map` needs `[const] FnOnce` + `Destruct`.
- Every generated `Default` is a `const impl` under `nightly` only (`konst_default`), so the caller needs
  `const_default` (ADR 0018, ADR 0030).
- Forms follow what they compute: a checked form is `const` exactly when its operator is (ADR 0021), an assignment
  exactly when its operator is (ADR 0020).
- The literal macro needs a `const` `try_make` (ADR 0034); the `step` overlay emits the unstable `Step` whatever `konst`
  says, a `const impl` only under `nightly` (ADR 0019); and bitflag forwards its `konst` to its value type, rejecting a
  nested `integral = [konst = …]` (ADR 0028).

### Constness per expansion mode

Revised 2026-12-17 (ADR 0041). The facet crate becomes the default, and the three expansion modes differ in where groups
live, not in what `konst` means:

- **Inline** (`without = external`): today's inline expansion; every group follows `konst` as above.
- **Default** (facet, `konst = stable` or below): every function that `konst = stable` makes `const` in the inline
  expansion stays inherent and inline, so a default type has exactly the stable-const set of a `without = external` one. Only
  rows that are non-const anyway move into facet traits; `konst_facet` stays off.
- **Nightly** (facet and `konst = nightly`, needing `facet_nightly`): every row goes through a `const` facet trait
  (`konst_facet`), with the gates below.
- Proofs and domains are `const` in every mode: they are associated constants and `const fn`s of `typekin-proof` (ADR
  0026), whatever `konst` says.

### Nightly gates

A type that needs any nightly group `const` (a `const` `Default`, `const` operators, `const impl` of the facet traits)
takes `konst = nightly` and the gates every nightly group needs: `const_trait_impl`, `const_cmp`, `const_ops`,
`const_convert`, `const_clone`, `const_destruct`, `derive_const`, plus `const_default` where a `Default` is generated.

### The `nightly` flag

- `with = nightly` (integral, its fixed-overlay entry points, float; off by default) permits every nightly-only item
  that is no constness. A type states in one place that its output needs nightly, checked at expansion, and the
  declaring crate adds each item's feature gate:
  - `Step`, which only the `step` overlay asks for (ADR 0014, ADR 0019): "the `step` overlay implements the nightly
    `Step`; add `with = nightly`". The flag alone adds no `Step`;
  - `storage = pattern` (ADR 0012): "pattern storage is a nightly feature; add `with = nightly`";
  - `funnel_shl` and `funnel_shr` (`core_bits`, unsigned), newer than `rust-version` (`Gate::Nightly`); `const` with
    their group;
  - on a float, `::core::fNN::math` as the math provider (`MathProvider::Nightly`), with `float_math` on unless
    `without = float_math`. `math` takes `core | std` and names no nightly provider; `math` beside `with = nightly` is
    an error at `math` (ADR 0004).
- `konst = nightly` stays separate and independent: neither implies the other.

### `rust-version`

`rust-version = "1.97"`: the oldest stable that compiles the default integral output. Float constness (the rounding
family and `mul_add` `const`, `sqrt` and its relatives not) follows it (ADR 0004).

## Rejected alternatives

- **`konst = true | false`.** `true` meant nightly-only, so there was no way to ask for stable const.
- **The facet default moving stable-const functions into non-const traits** (what `with = external` under `konst = stable`
  does, ADR 0038): with the facet crate as the default it would silently drop stable constness for every user. The default
  mode keeps them inline (ADR 0041).
- **Per-group `konst_*` flags** (about 35: `konst_add`, `konst_math`, `konst_try_make`, `konst_facet`, …, in families under
  the master, each defaulting to the level above, e.g. `konst = none, with = [konst_math], without = [konst_add]`).
  Implemented first and removed (`4e43d51`). Their only use was mixed constness, one nightly group `const` on an
  otherwise stable type or one stable group off, and each had to be resolved, layered through overlays, kept in
  agreement with the facet crate (an explicit `konst_*` that disagreed with `konst_facet` was an error), checked against a text
  owner (a `konst_*` the owner could not make `const` was an error), forwarded into a bitflag's nested integral (a
  conflicting nested setting was an error), and named in `packed`'s rejections. Removing them removed those diagnostics
  with them.
- **Keeping a few overrides** (`konst_default`, `konst_facet`). They are the most useful ones, but each still needs the
  layering and agreement checks; `konst = nightly` already enables them.
- **`without = konst_try_make` for a non-`const` callback.** It covered half the case: `none` was then the only answer
  and took `const` from every read, which `read` keeps.
- **The `nightly` Cargo feature** (added in `df99e66`), which flipped the default `konst` to `nightly`. Through Cargo
  feature unification one crate enabling it changed every other crate's types in the same build, against "enabling an
  unrelated feature must not silently require a new nightly gate". Nightly constness is chosen per type.
- **`with_const_map_fn`.** `konst = nightly` covers it; it survived only for compatibility.
- **An explicit `konst` required, without a default** (`5cb75a7`). It kept the option of adding a default later without
  a breaking change; the default arrived as `stable` (`8deb1e7`).
- **`text` silently defaulting to `const`, then `text` requiring an explicit `konst`.** All macros share the same
  optional `konst`.
- **Treating every integer forward as stable.** A stable smoke test failed on the funnel shifts.
- **The funnel shifts under `konst = nightly`** (`Gate::NightlyKonst`). Tied a function's presence to constness;
  replaced by `with = nightly` (2026-12-12).
- **Adaptive downgrade or a const-safe subset** (drop `const` when a validator or `map` closure is non-const). Constness
  is the caller's decision ("if `konst` is specified, it will so effect map and arbitrary validators as well. It's the
  library users' call"), and a predictable API beats one that silently gets weaker.
- **Deciding `read` by what the callback is.** A proc macro cannot see whether a path names a `const fn`; constness
  follows the configuration, here whether there are callbacks.
- **A `Konsts` group for validating functions**, gated by `read`. Every site that mixes reads and validation would list
  it beside its own group, and the "any stable group" rule of `Konst::enables` would need an exclusion; one predicate
  per family is simpler.
- **The name `reads`.** The level names a mode, like `stable`; `read` is shorter and reads as one.
- **Validation helpers always `const`.** That makes `konst = none` useless for non-const validators.
- **Bitflag's internal integral always `nightly`.** The nested value follows the caller's mode.
- **The stable policy repeated at each emitter, or string registries (`KONST_FLAGS`).** One typed `Konsts` enum with one
  `KonstRow` table decides.
- **`rust-version` 1.90 (also 1.86 and 1.94 considered).** The 1.90 floor covered floats only; the default integral
  output (`core_bits`' `highest_one`, …) already failed on 1.96.
- **One opt-in per nightly item** (`with = range` for `Step`, `math = nightly`, `storage = pattern` alone). Implemented
  first and replaced by the flag (`e6dc8ea`): each was opted into on its own and failed in rustc, not at the key, when
  the crate lacked the feature gate, and nothing showed in one place what unstable output a type used.
- **Folding nightly items into `konst = nightly`.** Constness and unstable items are separate choices.
- **`with = nightly` alone adding `Step` wherever a type can step.** Tried first and replaced by the `step` overlay
  (`5fc84df`): a type that could not step got none silently, and every nightly type gained a `Step` impl whose feature
  gate its crate then needed.
- **Cutting the nightly items.** `Step` and pattern storage give what nothing on stable can, and `::core::fNN::math` is
  the only float math under `no_std`.

## Consequences

- Adding a const API means putting it in a `Konsts` group (a `KonstRow` with its stable bit), deciding whether it calls
  user code (`read`), and gating any sub-operation that needs nightly.
- An invalid const configuration fails in rustc instead of quietly producing a weaker API.
- A non-`const` callback costs only the functions that run it, under `read`; without callbacks, `read` is `stable`.
- A `Within` target under `read` cannot check a source's table against its own validation, so a target with callbacks
  fails the proof where `stable` with a `const` callback would pass, the same outcome as `none` (ADR 0026).
- Mixed constness (one nightly group on a stable type) is not expressible; such a type takes `konst = nightly` and its
  gates.
- Everything unstable that a type's output uses besides constness is visible in one flag, and `without = nightly` (or
  omitting it) removes it all.
