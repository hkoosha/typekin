# ADR 0032: Declarative text constraints

- Status: Accepted

## Context

A callback can check a length limit or an alphabet, but its result alone cannot identify the offending character or
prove that one wrapper's values fit another. Both uses need a precise description of the accepted strings.

## Decision

Describe size in **UTF-8 bytes** and membership in **Unicode scalar values**. This makes storage limits agree with
`str::len` without treating individual bytes of a multibyte character as characters.

```rust
#[typekin::text(len = 1..=63, chars = [ascii_lowercase, ascii_digit, '-'], error = SlugError)]
pub struct Slug(String);

#[typekin::text(forbid = ascii_control, allow = '\t', case = lower)]
pub struct FieldValue(String);
```

`len` takes a single nonnegative range. Interpret bounds as `u64` even on narrower targets so a large limit never wraps.
Reject empty and unrestricted ranges. Character lists are unions of literals and Rust ASCII classes. Start with `chars`
(all characters if absent), subtract `forbid` except for its `allow` members, then apply `case`. `lower` excludes ASCII
uppercase letters and `upper` excludes ASCII lowercase letters. Neither transforms the input. An exception to `forbid`
cannot override `chars` or `case`.

Reject redundant or contradictory declarations, such as an exception outside `forbid`, an entirely excluded alphabet or
`case = lower` on digits alone. A literal `domain` stands alone (ADR 0030).

Check length first, then scan once for the first disallowed character, before parsing or calling user code. Use a
combined membership test and identify the failing rule only on rejection, in `chars`, `forbid`, `case` order. A named
error carries the actual length or the character and its byte offset. Display the character escaped so a control
character cannot disappear or split a log line. Serde can report the length or escaped character even with a unit error.

Publish inclusive byte bounds and sorted inclusive code-point ranges in `TextKin::DOMAIN` (ADR 0026). With a private
field these are guarantees even alongside callbacks or parsing: additional checks can only narrow the set. They suffice
to prove the declarative part of a friend conversion, not arbitrary validation (ADR 0025).

For a private `String` validated solely by these constraints, an append leaves every old character valid. Check the new
total length and scan only the suffix, reporting offsets in the complete result. Take the prefix length from the
consumed wrapper, never from a caller. A visible field, other edits or a whole-string predicate defeat this argument and
require full validation.

## Evidence

In an optimized x86-64 benchmark building 100,000 bytes one push at a time, scanning the whole result averages about 22
microseconds per push versus about 8 nanoseconds for suffix validation, both inline and through shared traits. The
difference grows with the prefix length: repeated full scans do quadratic work.

## Rejected alternatives

- Combining constraints with a literal domain either excludes a listed member or adds a redundant test.
- Unicode case classes require larger tables for validation and containment. ASCII case has compact, predictable
  semantics; protocols with other rules can use a callback.
- Presets such as `token` obscure the exact alphabet. A preset for a DNS label would also need positional rules that an
  alphabet cannot express.
- A public append check taking an arbitrary buffer and offset would let callers exempt an invalid prefix. Separate
  wrapper constants for length and alphabet would split the facts from their trust guarantee.

## Consequences

The same constraints serve runtime checks, constant literals and containment proofs. They cannot express order,
normalization or a count of user-perceived characters. For example, `é` is one scalar but occupies two bytes.
