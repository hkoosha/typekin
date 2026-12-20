---
type: domain
title: "Text"
description: "Supported owners, consuming edits and validation of text values."
sources:
  - resource: "typekin text owner, constraints and method tables; ADRs 0031–0033"
---
# Text

## Ownership and mutation

- `text` must not expose `DerefMut`, `AsMut<str>`, `&mut String`, or another alias that can leave a live wrapper
  invalid, whatever its owner. Checked mutation (a `String` text only: `map`, `+`, `try_push` …) consumes the wrapper,
  mutates its `String`, validates, and returns `Result`; on error it drops the candidate rather than returning or
  restoring the original. String operations can still panic on invalid indices or UTF-8 boundaries.
- A text's owner (`TextOwner`, ADR 0031) is decided once from the field type, and every capability that differs is a row
  field or method of it, never a `match` on the field type in an emitter: `Box<str>` and `Arc<str>` have no edits,
  `capacity`, `into_bytes`, or `EMPTY`; `&'static str` is `Copy` and has no `FromStr`, `try_from_str`, `TryFrom<&str>`,
  `TryFrom<String>`, `From<&str>`, or `Deserialize` (Serde generates `Serialize` only). What an owner cannot have is off
  by default, and an explicit `with` of it (`from_str`) is an error at the flag; `konst` makes `const` only what the
  owner can (`TextOwner::allows`). A `&'static str` text's `try_make`, `is_valid`, `into_inner`, and literal constructor
  are `const` by `konst_try_make` (from `stable_1_97`), so its literal macro yields a constant. Use `konst = none`
  for `parsed` or a runtime callback on a static text.

## Contracts shared with other families

- [Validation order, allocation, Default and Serde](wrappers.md); [error payloads](../governance/errors.md).
- [TextMake and comparisons](friends.md), [implied checks and owner conversion](within.md#typekin-friends).
- [Text literals](hiding.md#numeric-and-text-literals), [const requirements](constness.md), [facet text methods](facets.md#family-specific-traits).
- [Worked append check](project.md#example-a-forbidden-character-appended-to-a-string) for inline and facet paths.
