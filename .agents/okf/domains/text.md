---
type: domain
title: "Text"
description: "Supported owners, consuming edits and validation of text values."
sources:
  - resource: "typekin text configuration, constraints, owner and method tables, TextMaker and text constraint fixtures; ADRs 0030–0033"
---
# Text

## Ownership and mutation

- A text-backed type is non-generic. `try_make` takes its owner; input `From` conversions are for unrestricted text only.
  For owners that accept short-lived inputs, `from_str` controls `FromStr` independently of the other conversions.
  A `Make` callback returns the target owner.
- Never expose `DerefMut`, `AsMut<str>`, `&mut String`, or another alias that can leave a live type invalid. Edits
  consume a `String`-backed type, reuse its buffer and validate the result. On rejection, discard the candidate: `map`
  and `try_*` edits return the construction error, but `+` panics. Preserve the caller's location for `String` panics
  on invalid indices or UTF-8 boundaries.
- A text's owner (`TextOwner`, ADR 0031) is decided once from the field type, and every capability that differs is a row
  field or method of it, never a `match` on the field type in an emitter: `Box<str>` and `Arc<str>` have no edits,
  `capacity`, `into_bytes`, or `EMPTY`; `&'static str` is `Copy` and has no `FromStr`, `try_from_str`, `TryFrom<&str>`,
  `TryFrom<String>`, `From<&str>`, or `Deserialize` (Serde generates `Serialize` only). What an owner cannot have is off
  by default, and an explicit `with` of it (`from_str`) is an error at the flag. Resolve constant calls against the
  [compiler baseline](constness.md#compiler-baseline-and-requirements): a validated `try_make` needs both a constant
  borrow and disposal of the rejected owner. A static slice supports both from `stable_1_97`; its literal can be a
  constant too. Use `konst = none` when a runtime callback or `parsed` would otherwise be called in a const constructor.

## Membership and failures

- `domain = {"tcp", "udp"}` is a set of distinct strings; `{}` admits nothing. Without a domain, follow the
  [shared validation order](backed-types.md#ingress-and-transformations) and stop at the first failure. Run `valid`
  callbacks on the original `&str` in declaration order. They return `bool` or, for `check -> Reason`,
  `Result<(), Reason>`; all callbacks naming a reason must name the same type.
- `len` is one nonnegative UTF-8 byte range. Reject empty or unrestricted ranges; compare bounds as `u64` even on
  narrower targets. Character lists combine character literals and Rust ASCII classes by union. Start with `chars`
  (all scalars by default), remove `forbid` except its `allow` members, then apply `case`: `lower` excludes ASCII
  uppercase, `upper` excludes ASCII lowercase. Never transform the text. Reject exceptions outside `forbid`, rules
  or members that have no effect, and an empty final alphabet.
- For private fields, publish inclusive byte bounds and sorted inclusive code-point ranges for
  [friend proofs](within.md#typekin-friends).
  Check length before scanning once for the first character outside the combined set. Attribute a rejection in
  `chars`, `forbid`, `case` order. Named errors retain the actual length or the character and its byte offset.
  Display the character escaped. Serde reports the length or escaped character even with `error = ()`.
- For a private `String` with only declarative constraints, `try_push`, `try_push_str` and `+` check total length
  and scan only the suffix. Take the starting byte offset from the consumed type, never the caller; report offsets
  in the complete result. Other edits, visible fields and whole-string checks require full validation.
- `parsed = T` validates with `T: FromStr` without caching `T`. `parsed()` reparses into an owned value; panic on
  rejection rather than assuming a parser cannot change its answer. A named error's `Parse(T::Err)` needs only
  `Display` from the parser error. Its display and Serde rejection append that explanation, not the input.

## Contracts shared with other families

- [Validation order, allocation, Default and Serde](backed-types.md); [error payloads](../governance/errors.md).
- [TextMake and comparisons](friends.md), [implied checks and owner conversion](within.md#typekin-friends).
- [Text literals](hiding.md#numeric-and-text-literals), [const requirements](constness.md), [facet text methods](facets.md#family-specific-traits).
- [Worked append check](project.md#example-a-forbidden-character-appended-to-a-string) for inline and facet paths.
