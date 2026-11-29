# ADR 0045: Declarative text constraints (`len`, `chars`, `forbid`, `allow`, `case`)

- Status: Implemented
- Date: 2026-11-29
- Related: `src/text_constraints.rs` (`Constraints`, `CharSet`, `CharClass`,
  `Case`, `CharRule`, `LenRange`), `src/text.rs` (`Cfg::verdict`,
  `reports_parts`, `parts_error`, `part_checks`, `typekin_implied_declared`,
  `make_typekin_source`, `TextName::SourceLength`, `SourceChars`,
  `CharacterScan`), `src/zz_lib.rs` (`Key::Len`, `Chars`, `Forbid`, `Allow`,
  `Case`; `Failure::TextLength`, `TextCharacter`; `Messages::rejection`),
  `examples/my_text_constraints.rs`; PLAN.md §2 P1; ADR 0006, ADR 0021, ADR
  0035, ADR 0040, ADR 0046

## Context

Text validated either a literal `domain` or opaque `valid` callbacks. Most real
text types differ only by length and allowed characters, and each got a
hand-written callback. Typekin could then neither name the offending part in the
error nor decide that one text type fits inside another for `typekin` friends
(ADR 0040), whose implication worked for literal domains only.

## Decision

### Keys

- `len = RANGE`: the byte length. It is parsed by the integral `domain` parser
  (`zz_domain::Domain`) and must be one range atom (`3..=30`, `1..`, `..=4096`,
  `2..8`): a set expression, a negative bound, a suffix other than `usize`, or a
  bound above `u64::MAX` is an error, and so is a range admitting no length
  (`5..5`, `..0`) or every length (`0..`, `..`), as for domains admitting every
  value or none. The message writes the range as written. A bound above
  `u32::MAX` fails rustc's `overflowing_literals` on 32-bit targets, as an
  integral constant out of the pointer width's range would.
- `chars = MEMBERS`: the only characters allowed. `forbid = MEMBERS`: characters
  never allowed. `allow = MEMBERS`: exceptions to `forbid`, which win over it.
  `MEMBERS` is one member or a bracketed list (`one_or_list`, as `valid` and
  `friend`); a member is a `char` literal or a class.
- Classes are the `char::is_ascii_*` method names without `is_` plus `ascii`:
  one enum, `CharClass`, with one `Named` table. Typekin computes a class from
  `u8`'s method of the same name, so a class means exactly what `char`'s does.
- `case = lower | upper` (`Case`, `Named`): `lower` rejects ASCII upper-case
  letters, `upper` ASCII lower-case ones. **Deviation from PLAN.md** ("no
  characters of the other case"): the case is ASCII only, and other letters
  pass. Unicode case would need Unicode tables in every scan, break the ASCII
  fast path for `case` alone, and give the implication check sets it cannot
  publish as short range lists; the plan's motivating shape is "no ASCII
  upper-case".
- `Key` gains `Allow`, `Case`, `Chars`, `Forbid`, and `Len` in alphabetical
  position (`Len` as the `bytes` profile adds it). Other sites report them as
  unknown attributes.

### Diagnostics

Every key must matter; each error is at the member or key value:

- an empty list (`chars = []`) and a member another member of the same key
  already holds, a duplicate included, reported at the later member (the
  messages are "duplicated", "is already in" the holding member);
- `allow` without `forbid`, and an `allow` member not wholly in `forbid`;
- a `forbid` member outside `chars`, and a `forbid` that rejects nothing the
  other constraints admit (all of it allowed back);
- a `case` that rejects nothing the other constraints admit
  (`chars = ascii_digit, case = lower`);
- constraints that admit no character at all (only the empty text).

### Meaning and order

- The characters a text may hold are one set, computed at expansion as sorted
  ranges of code points (`CharSet`): `chars` (every character without it), minus
  what `forbid` lists and `allow` does not, minus the other case. The
  constraints combine with each other and with `valid` callbacks by AND.
- Validation order: `len` (constant time), then the characters, then `parsed`
  (ADR 0046), then the callbacks in declaration order. The first failure
  decides. A rejected character is attributed to `chars` if it lies outside
  `chars`, else to `forbid` if it lies in `forbid` without `allow`, else to
  `case`.
- **`domain` stays exclusive**: `domain` beside any constraint key (or `parsed`)
  is an error at the later key's value. A literal domain lists every value, so
  each constraint is decided per literal at expansion: it would either reject
  nothing or contradict a literal. This keeps text's existing rule that `domain`
  and `valid` are alternatives; the constraints join the `valid` side.

### Generated validation

- One hidden
  `const fn __typekin_rejected_character(&str) -> Option<(usize, char, u8)>` per
  type with a character constraint (name in `TextName`): the byte offset, the
  character, and the rule (`CharRule` order, `0` chars, `1` forbid, `2` case).
  One pass over the bytes: an ASCII byte tests a `u128` mask of the accepted
  set; above ASCII the accepted set decides at expansion whether to skip the
  byte (every non-ASCII character passes), reject the character (none passes),
  or decode it (a `const` UTF-8 decode) and `matches!` its code point against
  the ranges. Where every member is ASCII the loop never decodes a passing
  character. The rule is computed only for the rejected character. No
  allocation. The scan is `const` whatever `konst` says: it calls nothing a flag
  decides, and the implication constant calls it.
- `is_valid` is the length test `&&` the scan's `is_none()` `&&` the rest;
  `try_make` with `error = ()` keeps using it.

### Messages and errors (ADR 0035)

- New `Failure` rows `TextLength` (`length`) and `TextCharacter` (`character`),
  and `Messages::rejection(failure, verdict)` for a static part whose verdict is
  the failing part's own, not the type's: `DisplayName: length not in 3..=30`,
  `DisplayName: character not allowed by chars`,
  `ToolId: character not allowed by forbid`,
  `Token: character not allowed by case`. A callback's rejection beside
  constraints keeps its own `{Type}: value rejected by {callbacks}`. The key is
  named, never its characters. `noun` replaces `{Type}`; `message` replaces
  every ingress rejection's static part (each is an ingress message), and
  context is still appended.
- Context: the length found, or the first rejected character written by
  `char::escape_debug` (`/` stays `/`, NUL is `\0`, a quote gets a backslash).
  **Deviation** from writing the character verbatim: a control character would
  otherwise be invisible or break a log line; the escape is context, the
  consumer's data, so the no-quote rule for typekin's words is unaffected.
- `error = Name` is an enum whenever the validation has parts (constraints,
  `parsed`, or a reason callback): `Length { length }`, `Chars`, `Forbid`,
  `Case` each `{ character, offset }` (the byte offset is a field, never in the
  message), then ADR 0046's `Parse`, then `Invalid` and `Rejected(Reason)` as
  before; only the variants the configuration can produce. `message()` is per
  variant; `Display` appends the variant's context. Without a foreign payload it
  derives `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, and `Hash`, as the
  zero-sized error does; with one (a reason, a `FromStr` error) it keeps ADR
  0035's hand-written `Debug` by `Display` and derives nothing. A variant holds
  at most a `char` and a `usize`, and `Result<Self, Name>` keeps `String`'s size
  (a test pins it): no `Result` grows. Bool-callback-only and `domain` types
  keep the zero-sized error.
- `error = ()` stays `()` everywhere. The Serde rejection names the part either
  way: a constraint rejection is the error's `Display` text
  (`DisplayName: length not in 3..=30: 42`), a callback rejection keeps
  `{message}: {value}[: {reason}]`.
- Panics (`of`, `+`, `with = default_or_panic`) keep one static message per type
  and kind, now with a composite verdict that names every rejecting key and
  callback, as integral joins domain and callbacks:
  `DisplayName: friend value rejected by len, chars`,
  `User: text addition result rejected by len, chars, not_admin`.

### `typekin` friends (amends ADR 0040 and ADR 0021's 2026-11-29 amendment)

- Every text type publishes two more hidden versioned constants:
  `__TYPEKIN_TEXT_V1_LENGTH: (usize, usize)`, the inclusive length bounds of its
  values (`(0, usize::MAX)` without `len`), and
  `__TYPEKIN_TEXT_V1_CHARS: &[(u32, u32)]`, its accepted set as sorted ranges
  (every code point without a character constraint). A `lax` type publishes the
  unconstrained values, like its `None` literal domain. A source with callbacks
  or `parsed` still publishes its declarative facts: validation is an AND, so
  they hold for every value.
- A target with declarative constraints computes `__TYPEKIN_TEXT_IMPLIED_{n}`
  as: the source's length bounds lie in `len`, and every source range lies in
  one target range (the target's ranges are maximal, so that is exactly
  containment; a `const fn` rustc evaluates), or every literal of the source's
  published domain passes the target's declarative check (the scan is `const`).
  The literal case falls out of the published values.
- What the constant implies is the declarative part only: the friend's `make`
  then still checks `parsed` and the callbacks (`rest_conditions`) and panics
  with the friend message; otherwise it validates fully. AGENTS.md's "a target
  with `valid` callbacks is never implied" now holds for literal-domain targets
  (which cannot have callbacks) and for the callbacks themselves.
- Tests: an implied source holding a value outside its own constraints
  (transmuted) passes unchecked (absence of validation, as the literal-domain
  tests do); a target wider in length but narrower in characters validates and
  rejects; an implied target still runs its callback; a literal source is
  implied.

### Other decisions

- `Default`: the derive is accepted when `len` admits `""` (every character
  constraint does); a `len` excluding it is an error at the derive.
  `with = default_or_panic` is for `parsed` and callbacks only, an error with
  constraints alone (decided at expansion) and when `len` excludes `""`.
- Mutating methods revalidate through `try_make`, unchanged.
- **No presets** (`token`, `label`, `printable`). `printable` is
  `chars = [ascii_graphic, ' ']`, and the RFC 9110 token is one `chars` list:
  names would add vocabulary without power. A DNS label needs positional rules
  (no leading or trailing hyphen) that no declarative key here expresses, and a
  preset that only approximated it would mislead.

## Rejected alternatives

- **Unicode case for `case`**: see the deviation above.
- **A range list of members** (`'a'..='z'`): classes and literals cover the
  shapes seen; ranges would need their own grammar beside the domain parser.
- **One check per key per byte**: up to three table tests per byte where one
  combined mask suffices; the rule is computed for the rejected character only.
- **A hidden error enum for `error = ()`**: a generated type in the consumer's
  module under `hide_in = none`; the scan's small rule code needs no type.
- **`&'static str` of the message in the error**: grows the payload (ADR 0035
  rejected it for the same reason); `message()` matches on the variant.
- **Listing the characters in the message**: they would need quotes (PLAN.md).
- **`domain` combined with constraints**: decided at expansion per literal, so
  it adds nothing a correct `domain` does not already say.

## Consequences

- Every text type gains `__TYPEKIN_TEXT_V1_LENGTH` and
  `__TYPEKIN_TEXT_V1_CHARS`; every checked-in text expansion is stale until
  regenerated (`my_text_exp.rs`, and the new `my_text_constraints_exp.rs`).
- The error-without-validation diagnostic now lists the constraint keys.
- `src/e2e/test_text_constraints.rs`, `src/unit/t_text_constraints.rs`, and the
  `no_std` alloc case `TEXT_CONSTRAINTS` cover the keys.
