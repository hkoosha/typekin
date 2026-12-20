---
type: domain
title: "Integer storage and layout"
description: "Representation choice, niches, raw borrowing and generated layout documentation."
sources:
  - resource: "typekin integral storage and maker emitters; ADRs 0011 and 0012"
---
# Integer storage and layout

## Representation selection

- `storage = default | enum | narrow | niche | pattern` (wrapper-wide; integral, its entry points, bitflag's nested
  `integral = [..]`; floats take only `default`) chooses how a private field is stored. Omitted, prefer enum storage under
  `unsafe_code = allow` for an owned integer field (`Cfg::owns_value`) with a common hull across pointer widths,
  narrower than the primitive and holding at most 256 values; never on bitflag value types. Otherwise use `NonZero`
  if the accepted domain excludes zero at every width (there is no `with = non_zero`), else the primitive. `default` keeps the primitive
  (or `NonZero` for a domain without zero), never enum. `enum` asks for enum storage (also under `deny`, up to 256
  values including holes, ADR 0012 Q21). `narrow` (changes `size_of`) stores the narrowest fixed-width primitive of
  the same signedness holding the common hull and smaller at every pointer width. Under `unsafe_code = allow` for a
  hull of at most 256 values it uses an enum over that primitive (a niche if a pattern is spare); it is rejected on
  bitflag values. `niche` (ADR 0012) stores a domain that admits 0 and excludes a value at every pointer width in `NonZero` with an excluded value
  moved onto 0 (`!raw` for unsigned `MAX` or signed `-1`, `raw ^ MIN` for signed `MIN`, else
  `raw.wrapping_sub(e)`, per pointer width where that differs); reads decode and writes encode only in
  `StoragePlan`. `pattern` (U6) stores `core::pat::pattern_type!(raw is lo..=hi)` over the hull (same at every
  width, any size); it needs `with = nightly`, `unsafe_code = allow`, and the caller's
  `#![feature(pattern_types)]`, typekin writes its `Copy`/`Clone` and `==` by hand (no structural `PartialEq`),
  and bitflag values reject it. Rewritten storage (enum, narrow, niche, pattern) requires a private field and
  `raw()` still exposes the primitive; it also rejects `AsRef<raw>` (an explicit `with = as_ref` beside it,
  automatic enum storage included, is an error naming `storage = default`); `NonZero` storage has `AsRef<raw>`
  only under `unsafe_code = allow` (U7; requesting it under `deny` is an error). `without = non_zero` suppresses
  the `NonZero` choice, not the declared domain's validation.
- Use the accepted domain, not the published API domain or a callback result, for storage facts. Include holes in the
  enum's discriminants but still reject them in validation. Keep arithmetic, ordering, hashing and serialization on
  the decoded value; a niche encoding need not preserve order.
- Route a fallible storage write (`StoragePlan::refusable`) through the same rejection as invalid input during
  validation, including an enum's range rejection or a safe `NonZero::new` on an encoded value. A refused write
  after a proof is an invariant failure, not an input error.

## Generated domain and layout documentation

- The annotated integral or float item's documentation gets generated paragraphs after its own doc comments
  (`Maker::type_docs`, ADR 0012): `# Domain` on every validated type (`ValidationCfg::summary`: the accepted domain as
  written, the callbacks, `refine`'s published domain, and whether failing operations panic or, under `checked`, nothing
  does) and `# Layout` where the stored bits are not the raw type's or reads assume a hull (`StoragePlan::layout_doc`:
  what is stored, the valid bit patterns, that other bits are undefined behavior which rustc's `improper_ctypes` lints
  do not flag, and the key that keeps the primitive). Change them with the storage or validation they describe.

Consult [unsafe-code precedence](../governance/configuration.md#unsafe-code-precedence), [proof safety](../governance/proof-safety.md) and [domain refinement](numeric-domains.md#accepted-and-api-domains).
