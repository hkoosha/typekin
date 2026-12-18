# ADR 0032: Declarative text constraints (`len`, `chars`, `forbid`, `allow`, `case`)

- Status: Accepted (implemented); the 2026-12-17 revision (facts published in the `TextDomain`): Accepted (not yet
  implemented)
- Date: 2026-11-29 (revised 2026-12-12; 2026-12-17: length and character facts published in the `TextDomain` through
  `TextKin`)
- Related: `typekin-macros/src/text/constraints.rs` (`Constraints`, `CharSet`, `CharClass`, `Case`, `LenRange`,
  `CharList`, `scan_fns`), `typekin-macros/src/text/maker.rs` (`parts_error`, `make_typekin_source`, `check_from_fn`),
  `typekin-macros/src/text/methods.rs` (`TextSite`), `typekin-macros/examples/my_text_constraints.rs`,
  `typekin-macros/src/ztests/e2e/test_text_constraints.rs`, `typekin-macros/src/ztests/unit/t_text_constraints.rs`,
  `typekin-macros/src/ztests/e2e/fx_no_std.rs`, `xscript/text_bench/bench.py` (see Evidence); ADR 0002, ADR 0007, ADR
  0010, ADR 0025, ADR 0030, ADR 0033, ADR 0034, ADR 0038, ADR 0041

## Context

Text validated either a literal `domain` or opaque `valid` callbacks. Most real text types differ only by length and
allowed characters, and each needed a hand-written callback. Typekin then could neither name the offending part in the
error nor decide that one text type fits inside another for `typekin` friends (ADR 0025), which could only compare
literal domains.

## Decision

### Keys

``` rust
#[typekin::text(
    len = 3..=30,
    chars = [ascii_alphanumeric, ' ', '-', '_'],
    error = DisplayNameError,
)]
pub struct DisplayName(String);

#[typekin::text(len = 1.., chars = ascii_graphic, forbid = ['/', '"'])]
pub struct ToolId(String);

#[typekin::text(forbid = ascii_control, allow = '\t', case = lower)]
pub struct FieldValue(String);
```

- `len = RANGE`: the byte length. It is parsed by the integral `domain` parser (ADR 0002) and must be one range atom
  (`3..=30`, `1..`, `..=4096`, `2..8`): a set expression, a negative bound, a suffix other than `usize`, or a bound
  above `u64::MAX` is an error, and so is a range admitting no length (`5..5`, `..0`) or every length (`0..`, `..`), as
  for domains admitting every value or none. The message writes the range as written. Lengths compare as `u64`, so a
  bound above a 32-bit target's `usize::MAX` keeps its meaning there: `..=4294967297` admits every length and
  `4294967296..` none.
- `chars = MEMBERS`: the only characters allowed. `forbid = MEMBERS`: characters never allowed. `allow = MEMBERS`:
  exceptions to `forbid`, which win over it. `MEMBERS` is one member or a bracketed list (as `valid` and `friend`); a
  member is a `char` literal or a class.
- Classes are the `char::is_ascii_*` method names without `is_`, plus `ascii`: `ascii`, `ascii_alphabetic`,
  `ascii_uppercase`, `ascii_lowercase`, `ascii_alphanumeric`, `ascii_digit`, `ascii_hexdigit`, `ascii_punctuation`,
  `ascii_graphic`, `ascii_whitespace`, `ascii_control` (`CharClass`, one `Named` table). Typekin computes a class from
  `u8`'s method of the same name, so a class means exactly what `char`'s does.
- `case = lower | upper` (`Case`): `lower` rejects ASCII upper-case letters, `upper` ASCII lower-case ones. Other
  letters pass.
- The keys are text keys; other sites report them as unknown attributes.

### Every key must matter

Each error is at the member or key value:

- an empty list (`chars = []`), and a member another member of the same key already holds, a duplicate included,
  reported at the later member ("duplicated `'a'`", "`'a'` is already in `ascii_lowercase`");
- `allow` without `forbid`, and an `allow` member not wholly in `forbid` ("`allow` lists exceptions to it");
- a `forbid` member outside `chars` ("`forbid` would reject nothing"), a `forbid` member wholly in `allow` or in it
  wherever `chars` admits it (also "`forbid` would reject nothing"), and a `forbid` that rejects nothing the other
  constraints admit;
- a `chars` member that `forbid` (without `allow`), `case`, or both reject entirely ("`chars` would admit nothing by
  it");
- a `case` that rejects nothing the other constraints admit (`chars = ascii_digit, case = lower`);
- constraints that admit no character at all, only the empty text.

### Meaning and order

- The characters a text may hold are one set, computed at expansion as sorted ranges of code points (`CharSet`): `chars`
  (every character without it), minus what `forbid` lists and `allow` does not, minus the other case. The constraints
  combine with each other, with `parsed` (ADR 0033), and with `valid` callbacks by AND.
- Validation order: `len` (constant time), then the characters, then `parsed`, then the callbacks in declaration order.
  The first failure decides. A rejected character is attributed to `chars` if it lies outside `chars`, else to `forbid`
  if it lies in `forbid` without `allow`, else to `case`.
- **`domain` stays exclusive.** `domain` beside any constraint key (or `parsed`) is an error at the later key's value:
  "`domain` lists every value; it cannot be combined with `len`, `chars`, `forbid`, `allow`, `case`, or `parsed`". A
  literal domain lists every value, so each constraint is decided per literal at expansion: it would either reject
  nothing or contradict a literal. This is text's rule that `domain` and `valid` are alternatives (ADR 0030); the
  constraints join the `valid` side.

### Generated validation

- One private `#[inline] const fn __typekin_rejected_character(&str, from: usize) -> Option<usize>` per type with a
  character constraint (names in `TextName`): the byte offset of the first rejected character from `from` (a character
  boundary) on. One pass over the bytes, each looked up in a `const TABLE: [u8; 256]` emitted as one byte string: an
  ASCII byte passes or rejects; a byte above ASCII passes (every non-ASCII character passes), rejects (none passes), or,
  where the accepted set holds some characters above ASCII and not others, makes the scan decode the character (a
  `const` UTF-8 decode) and test its code point against the ranges. Where every member is ASCII, the loop never decodes
  a passing character. No allocation, and no panic path where nothing is decoded.
- Beside it, a `#[cold] const fn __typekin_reported_character(&str, offset: usize) -> (char, u8)`: the rejected
  character and its rule (`CharRule` order: `0` chars, `1` forbid, `2` case), decoded and classified only where an error
  names them (`error = Name`, and Serde's message). `try_make` and `is_valid` under `error = ()` never call it.
- The scan is `const` whatever `konst` says: it calls nothing a setting decides, and the literal check (ADR 0034) and
  the `typekin` implication (ADR 0025) call it in constants.
- `is_valid` is the length test `&&` the scan's `is_none()` `&&` the rest; `try_make` with `error = ()` uses the same
  test.
- Appending edits check what they append. Where the whole validation is declarative constraints (no `parsed`, no `valid`
  callback; a literal `domain` excludes them anyway) and the field is private, a `String` text's check (ADR 0030) is
  `__typekin_check_from(text, 0)`, a private function as `const` as `try_make` that checks the length and the characters
  from a byte offset on. `try_push`, `try_push_str`, and `+` call it with the old length: the bytes before were a valid
  text, so they pass every character rule, and the first rejected character of the result, with its offset, lies in the
  appended part. The result and the error are `try_make`'s on the whole value, and building a text by pushes is linear,
  not quadratic. The facet crate's `TextEdit` (ADR 0038) does the same: the generated impl overrides its `try_push` and
  `try_push_str` with the inline bodies, which consume a valid `self` and measure the old length themselves. No public
  function takes a raw `String` with an offset whose prefix it trusts. The other edits and a visible field rebuild
  through `try_make`.

### Messages and errors (ADR 0007)

- `Failure` rows `TextLength` (`length`) and `TextCharacter` (`character`), and `Messages::rejection(failure, verdict)`
  for a static part whose verdict is the failing part's own, not the type's: `DisplayName: length not in 3..=30`,
  `DisplayName: character not allowed by chars`, `ToolId: character not allowed by forbid`,
  `Token: character not allowed by case`. A callback's rejection beside constraints keeps
  `{Type}: value rejected by {callbacks}`. The key is named, never its characters. `noun` replaces `{Type}`; `message`
  replaces every ingress rejection's static part (each is an ingress message), and context is still appended.
- Context is the length found, or the first rejected character written by `char::escape_debug` (`/` stays `/`, NUL is
  `\0`, a quote gets a backslash), so a control character neither disappears nor breaks a log line. The escape is
  context, the consumer's data, so the no-quote rule for typekin's own words is unaffected.
- `error = Name` is an enum whenever the validation has parts (constraints, `parsed`, or a reason callback):
  `Length { length }`, then `Chars`, `Forbid`, `Case`, each `{ character, offset }` (the byte offset is a field, never
  in the message), then `Parse` (ADR 0033), then `Invalid` and `Rejected(Reason)` (ADR 0007); only the variants the
  configuration can produce. `message()` is per variant; `Display` appends the variant's context
  (`DisplayName: length not in 3..=30: 2`). Without a foreign payload it derives `Clone`, `Copy`, `Debug`, `PartialEq`,
  and `Eq`, as the zero-sized error does; with one (a reason, a `FromStr` error) it writes `Debug` by the payload's
  `Display` and derives nothing. A variant holds at most a `char` and a `usize`, and
  `Result<DisplayName, DisplayNameError>` keeps `String`'s size (`result_keeps_the_size_of_string`): no `Result` grows.
  Types with only `bool` callbacks or a `domain` keep the zero-sized error.
- `error = ()` stays `()`. The Serde rejection names the part either way: a constraint rejection is the error's
  `Display` text (`DisplayName: length not in 3..=30: 42`); a callback rejection keeps `{message}: {value}[: {reason}]`.
- Panics (`of`, `+`, `with = default_or_panic`) keep one static message per type and kind, with a composite verdict that
  names every rejecting key and callback, as integral joins domain and callbacks:
  `DisplayName: friend value rejected by len, chars`, `User: text addition result rejected by len, chars, not_admin`.
- An `error = Name` without any validation is an error; its diagnostic lists the constraint keys.

### Published facts

Every text type publishes, beside ADR 0030's literal values, two facts in its `TextDomain` (`TextKin`, ADR 0026; until
2026-12-17 the public constants `TEXT_LENGTH` and `TEXT_CHARS`):

- `length()` (`with_length(lo, hi)`): the inclusive byte-length bounds of its values as `u64`, `(0, usize::MAX as u64)`
  without `len`;
- `chars()` (`with_chars`): its accepted set as sorted inclusive code-point ranges (`(u32, u32)`), every code point
  without a character constraint.

A type with a visible field publishes every length and every code point, whatever its constraints: code outside it can
store any text.

A type with callbacks or `parsed` still publishes its declarative facts: validation is an AND, so they hold for every
value. A target with declarative constraints compares a `typekin` source's facts against its own to skip what they imply
(ADR 0025).

### Other rules

- `Default`: `#[derive(Default)]` is accepted when `len` admits `""` (every character constraint does), else an error at
  the derive: "`Default` builds "", which `len` does not admit; remove `Default`". `with = default_or_panic` is for
  `parsed` and callbacks only: with constraints alone it is an error (typekin decides `""` at expansion), and so is one
  where `len` excludes `""` (ADR 0030).
- Mutating methods revalidate through `try_make`, as every text edit does.
- A type whose whole validation is constraints gets the literal macro by default (ADR 0034).

## Rejected alternatives

- **Unicode case for `case`.** Unicode case would need Unicode tables in every scan, break the ASCII fast path for
  `case` alone, and give the implication check sets it cannot publish as short range lists. The motivating shape is "no
  ASCII upper-case"; an earlier formulation, "no characters of the other case", was narrowed to ASCII for these reasons.
- **Presets (`token`, `label`, `printable`).** `printable` is `chars = [ascii_graphic, ' ']`, and the RFC 9110 token is
  one `chars` list: names would add vocabulary without power. A DNS label needs positional rules (no leading or trailing
  hyphen) that no declarative key here expresses, and a preset that only approximated it would mislead.
- **A range list of members (`'a'..='z'`).** Classes and literals cover the shapes seen; ranges would need their own
  grammar beside the domain parser.
- **One check per key per byte.** Up to three table tests per byte where one combined mask suffices; the rule is
  computed for the rejected character only.
- **A hidden error enum for `error = ()`.** It would add a generated type to every constrained text that asked for none;
  the scan's small rule code needs no type.
- **The message as a `&'static str` in the error.** It grows the payload; `message()` matches on the variant (ADR 0007).
- **Listing the characters in the message.** They would need quotes, which typekin's words never contain (ADR 0007).
- **Writing the rejected character verbatim.** A control character would be invisible or break a log line.
- **Public constants `TEXT_LENGTH` and `TEXT_CHARS`** (until 2026-12-17; superseded). Names on every text type colliding
  with the user's items; the `TextDomain` holds the same facts with their trust (ADR 0026, ADR 0030).
- **`domain` combined with constraints.** Decided at expansion per literal, so it adds nothing a correct `domain` does
  not already say.

## Consequences

- Most text types need no callback: their errors name the part, their messages the key, and `typekin` friends can prove
  containment between them.
- Every text type publishes its length and character facts through `TextKin`, in every expansion mode (ADR 0041); no
  generated item on the type can collide with the user's.
- `test_text_constraints.rs`, `t_text_constraints.rs`, and the `no_std` alloc case `TEXT_CONSTRAINTS` cover the keys.

## Evidence

The scan table, the cold report, the appending edits (inline and the facet crate's, then through a `try_construct_appended`
hook since removed), and the linear `CharList::parse` (2026-12-12) were measured with `xscript/text_bench/bench.py`,
once on `wt/base10` (commit `3a7f03d`, `git archive` into a scratch directory, label `before`) and once on the change
(label `after`); its docstring has the commands. rustc 1.102.0-nightly (cb1dc3302 2026-12-11), x86-64 Linux
(`x86_64-unknown-linux-gnu`, AMD Ryzen 9 9950X3D2, 32 threads). The benchmark crate is the default release profile
(`opt-level = 3`) with `typekin/facet_alloc`; a call's time is the best of 7 batches of 5 000 000 calls, a push's the best
of 7 loops of 100 000 pushes through an `#[inline(never)]` function (both in ns per call); instructions are the probe
function's in the release assembly. The compile crates are `cargo check` (dev profile), the median of 5 runs after
touching `lib.rs` with dependencies built, and the average `#[typekin::text]` expansion (`-Zmacro-stats`).

+---------------------------------------------------------+--------------+--------------+------------+-----------+
| probe                                                   | before ns    | after ns     | before ins | after ins |
+=========================================================+==============+==============+============+===========+
| `slug_ok`: 63-byte slug accepted, `error = ()`          | 48.74        | 16.28        | 88         | 15        |
+---------------------------------------------------------+--------------+--------------+------------+-----------+
| `slugn_err`: rejected at byte 62, `error = Name`        | 26.85        | 12.87        | 91         | 26        |
+---------------------------------------------------------+--------------+--------------+------------+-----------+
| `acc_ok`: 66 bytes with `é` and `€`, decoded            | 24.79        | 15.44        | 98         | 82        |
+---------------------------------------------------------+--------------+--------------+------------+-----------+
| `field_push`: inline `try_push`, building 100 000 bytes | 21914.61     | 7.71         | 137        | 146       |
+---------------------------------------------------------+--------------+--------------+------------+-----------+
| `facet_field_push`: the same under `with = external`             | 21629.64     | 7.69         | merged     | 146       |
+---------------------------------------------------------+--------------+--------------+------------+-----------+

+-----------------------------------------------+-----------------+----------------+-------------+------------+
| crate                                         | before check s  | after check s  | before B    | after B    |
+===============================================+=================+================+=============+============+
| `many`: 100 types, `len`, `chars`, `forbid`,  | 0.66            | 0.64           | 29 857      | 32 239     |
| `case`                                        |                 |                |             |            |
+-----------------------------------------------+-----------------+----------------+-------------+------------+
| `big`: one `chars` list of 3000 characters    | 7.96            | 0.05           | 24 943      | 28 274     |
+-----------------------------------------------+-----------------+----------------+-------------+------------+

- The accepted slug's loop is a table load and a compare per byte instead of a `u128` shift (twelve instructions per
  byte here); its bounds-check and decoding panics leave the hot function, which only the cold report keeps.
- A push was quadratic: each one rescanned the whole text. It is now constant per push, under `external` too: the inline and
  the facet crate probes compile to the same 146 instructions (before, LLVM merged the two identical bodies, so
  `facet_field_push` has no symbol of its own).
- `big` was quadratic in `CharList::parse` (every member against every other, with fresh sets); `many` stays within the
  run-to-run noise (0.59 to 0.75 s for either), with an expansion 8% larger (the cold report and what is now
  `__typekin_check_from`).
- Since ingress validates before it allocates (ADR 0030, Evidence), the appends call `__typekin_check_from` on the
  `&str` and build the value after; the two push probes then took 7.31 and 7.21 ns with 130 and 143 instructions, the
  same calls in a different register and block layout, and `many`'s expansion 35 044 B per type.
- With the facet crate's `try_construct_appended` hook removed (2026-12-14; the appends override `try_push` and
  `try_push_str` instead), `bench.py` against `c5d6e9c` (`before`) and the change (`after`), rustc 1.102.0-nightly
  (995a63205 2026-12-14): `facet_field_push` went from 143 to 130 instructions, the inline `field_push`'s count, at 7.28
  and 7.30 ns; every ingress kept its allocation counts (one accepted, none rejected); `many`'s expansion grew from 31
  343 to 32 445 B per type, the `typekin::proof` impls of ADR 0026.
- Across four runs of each label the instruction counts and expansions were identical; `slug_ok`, `slugn_err`, and the
  pushes varied by under 8%, `acc_ok` after by 15.4 to 24.3 ns (code placement of its decoding loop), against 24.8 to
  27.0 ns before.
- **Assembly** (ADR 0040; `typekin-macros/src/ztests/e2e/asm_case_text_scan.rs`, rows `TEXT_SCAN_OPERATIONS`,
  `TEXT_SCAN_LAYERED_OPERATIONS`, and `TEXT_SCAN_CONTROL_OPERATIONS`, tests `test_text_scan_asm.rs`): `Slug`, a
  `&'static str` text with `len = 1..=63`, `chars = [ascii_lowercase, ascii_digit, '-']`, and `error = ()`, so
  `try_make` allocates and decodes nothing. Its `try_make` matches the hand-written check (the length test, then a scan
  returning the first byte whose entry in a 256-entry table of rejected bytes is set, `#[inline]`) at opt-levels 2 and 3
  on x86-64 (LLVM merges the two bodies) and differs at 0. At 1 and s it is longer, 21 instructions against 17 and 18
  against 16: `try_make`'s layers (an `#[inline]` check returning `Result<(), ()>` over an `#[inline(always)]`
  predicate) leave a second test of the table byte after the loop. The same check behind those layers
  (`written_text_scan_make`) matches at 1 and s. At z `try_make` is not longer (15 instructions against 21;
  `assert_not_longer`). The control, the scan's shape before the table (each byte tested against a `u128` mask of the
  accepted ASCII characters, 31 instructions at 2 and 3), differs at 1, 2, 3, and s (`Expect::DiffEach`). Negative
  control: with the scan `#[inline(never)]`, the comparisons fail at 1, 2, 3, and s; z's count does not catch it (the
  call is shorter). Counts: `xscript/asm_probe_count/count.py`, rustc 1.102.0-nightly (fb83c26bd 2026-12-12),
  `x86_64-unknown-linux-gnu`, the fixtures' release profile.
