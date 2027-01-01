---
type: domain
title: "Integer storage and layout"
description: "Representation choice, niches, raw borrowing and generated layout documentation."
sources:
  - resource: "typekin integral storage and maker emitters; ADRs 0011 and 0012"
---
# Integer storage and layout

## Representation selection

- Only a storage overlay chooses how a private integer field is stored (`OverlaySpec::storage`, `Overlays::storage`,
  ADR 0014): `plain_storage`, `enum_storage`, `narrow_storage`, `niche_storage`, `pattern_storage`. It has a say on
  nothing else, and the last one in the list wins. A fixed-overlay entry point takes none; a bitflag's nested
  `integral = [overlay = ..]` takes only storage overlays; floats take none.
- Without one, prefer enum storage where the type may use `unsafe` (its overlay `unsafe`, or the build's
  [`always_required`](../governance/configuration.md#unsafe-code-precedence)), for an owned integer field
  (`Cfg::owns_value`) with a common hull across pointer widths, narrower than the primitive and holding at most 256
  values; never on bitflag value types. Otherwise use `NonZero` if the domain excludes zero at every width (there is no
  `with = non_zero`), else the primitive.
- `plain_storage` keeps the primitive (or `NonZero` for a domain without zero), never an enum.
- `enum_storage` asks for the enum, also in safe output, up to 256 values including holes (ADR 0012 Q21).
- `narrow_storage` (changes `size_of`) stores the narrowest fixed-width primitive of the same signedness holding the
  common hull and smaller at every pointer width. With `unsafe`, a hull of at most 256 values becomes an enum over that
  primitive (a niche if a pattern is spare). Bitflag values reject it.
- `niche_storage` (ADR 0012) stores a domain that admits 0 and excludes a value at every pointer width in `NonZero` with
  an excluded value moved onto 0 (`!raw` for unsigned `MAX` or signed `-1`, `raw ^ MIN` for signed `MIN`, else
  `raw.wrapping_sub(e)`, per pointer width where that differs); reads decode and writes encode only in `StoragePlan`.
- `pattern_storage` (U6) stores `core::pat::pattern_type!(raw is lo..=hi)` over the hull (same at every width, any
  size). It needs the feature `nightly`, the overlay `unsafe` (`overlay = [pattern_storage, unsafe]`) or
  `always_required`, and the caller's `#![feature(pattern_types)]`. Typekin writes its
  `Copy`/`Clone` and `==` by hand (no structural `PartialEq`), and bitflag values reject it.
- Rewritten storage (enum, narrow, niche, pattern) requires a private field, and `raw()` still returns the primitive. It
  has no `AsRef<raw>`: an explicit `with = as_ref` beside it, automatic enum storage included, is an error naming
  `plain_storage`. The one exception is a type without the overlay `unsafe` under `always_required`: with an explicit
  `with = as_ref` it gets no automatic enum and keeps its primitive, while a default `AsRef` is dropped.
  `NonZero` storage lends the raw value through core's `From<&NonZero<T>> for &T`, with and without
  `unsafe`. `without = non_zero` suppresses the `NonZero` choice, not the declared domain's validation.
- Use the set of the domain, not a callback result, for storage facts. Include holes in the
  enum's discriminants but still reject them in validation. Keep arithmetic, ordering, hashing and serialization on
  the decoded value; a niche encoding need not preserve order.
- Route a fallible storage write (`StoragePlan::refusable`) through the same rejection as invalid input during
  validation, including an enum's range rejection or a safe `NonZero::new` on an encoded value. A refused write
  after a proof is an invariant failure, not an input error.

## Generated domain and layout documentation

- The annotated integral or float item's documentation gets one generated line after its own doc comments
  (`Maker::type_docs`, ADR 0012), on every validated type: ``domain = `1..`, storage = `NonZeroU64` ``. The first part
  is the domain and the callbacks (`ValidationCfg::summary`), the second what the field holds
  (`StoragePlan::layout_doc`), with the encoding of niche storage. Change them with the storage or validation they
  describe.

Consult [unsafe-code precedence](../governance/configuration.md#unsafe-code-precedence), [proof safety](../governance/proof-safety.md) and [numeric domains](numeric-domains.md#published-and-accepted-values).
