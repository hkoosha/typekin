# ADR 0048: `bytes`, fixed-width byte identifiers

- Status: Implemented
- Date: 2026-11-29
- Related: `src/bytes.rs` (`BytesMaker`, `BytesFlag`, `BytesFmt`, `BytesName`),
  `src/zz_lib.rs` (`Key::Fmt`, `Key::Len`, `Site::Bytes`, `Failure::Syntax`,
  `Failure::HexDigit`), `src/e2e/machinery/alloc.rs` (`allocations_during`);
  PLAN.md P4; ADR 0005, ADR 0015, ADR 0021, ADR 0025, ADR 0035

## Context

Hardware and protocol identifiers (serial numbers, device UIDs, MAC-like values)
are `[u8; N]` written as `2N` hex digits. Integral wrappers cannot hold arrays,
and `fmt_hex_lower` forwards to the primitive's `LowerHex`, which is not
fixed-width. Consumers hand-wrote `from_bytes`, `bytes`, a zero-padded hex
`Display`, a `FromStr` of exact length that accepts either case, and Serde
through the string.

## Decision

- **A new entry point, `#[typekin::bytes(..)]`**, in the flat module
  `src/bytes.rs`, shaped like `text`: parse the configuration and the item,
  validate them, emit through `Envelope` (`hide_in` on by default, as for
  `text`), a `const _` lint scope, and the error beside the item.

- **The item** is a non-generic tuple struct with exactly one `[u8; N]` field,
  `N` an integer literal of at least 1. Typekin needs `N` at expansion (the
  messages say `24 hex digits`; the buffers are `[u8; 2N]`), so a constant path
  as the length is an error asking for the literal. `[u8; 0]` is an error: it
  identifies nothing.

- **`len = N` is optional and redundant** (deviation from the plan's syntax,
  where it looks required): the field already says `N`, so `len` is accepted as
  documentation and must equal the field's length, else an error at `len`.
  Requiring it would make every declaration say the length twice.

- **`fmt = hex_lower | hex_upper`** (`BytesFmt`, a `Named` table), `hex_lower`
  by default. It chooses the case written by `Debug`, `Display`, Serde, and the
  error's appended bytes; reading always accepts either case. Base32/64 are left
  out, as the plan says.

- **Construction and access.** Without `valid`: `from_bytes(bytes) -> Self` and
  `From<[u8; N]>`. With `valid` callbacks (`fn(&[u8; N]) -> bool`, declaration
  order, all must admit): `try_from_bytes(bytes) -> Result<Self, E>` and
  `TryFrom<[u8; N]>` with the same error; there is then no `from_bytes` (a
  function never changes its signature, and an unchecked constructor would skip
  validation). `E` is the rejected `[u8; N]` with `error = ()`, as integral's
  `try_make` returns its raw value, and `Name` with `error = Name`. There is no
  panicking constructor: nothing calls one, and `try_from_bytes(..).unwrap()`
  says what it does. `bytes(&self) -> &[u8; N]`, `to_bytes(self) -> [u8; N]`
  (`to_` because the type is `Copy`), `From<Type> for [u8; N]`, and
  `AsRef<[u8]>`. The public function names come from the `BytesName` table.

- **Constness.** `konst = none | stable | nightly`, `stable` by default, with no
  `konst_*` flags (the shared `Konsts` table is untouched). `stable` and
  `nightly` make every inherent function `const`, `try_from_bytes` included, so
  `valid` callbacks must be `const fn` unless `konst = none`; typekin never
  drops `const` for what validation calls (ADR 0015). `nightly` also derives
  `Clone` and the comparisons with `derive_const` and makes the consumed
  `Default` a `const impl`.

- **Traits.** `Copy`, `Clone`, `PartialEq`, and `Eq` always; `PartialOrd`/`Ord`
  (byte by byte, the array's order) and `Hash` by default (flags `ord`, `hash`).
  `PartialEq` is derived, so constants match as patterns. `Debug` (flag `debug`,
  on) writes `DeviceUid(00a1…)`, the hex form in the type's case, through
  `debug_tuple`. `#[repr(transparent)]` by default (flag `repr`). `Copy` is
  derived before `Clone`, so the derived `Clone` is `*self` and the nightly
  `derive_const(Clone)` does not need a const `Clone` for arrays.

- **Flags** (`BytesFlag`, own `FlagRow` table): `debug`, `hash`, `ord`, `repr`
  on; `display`, `from_str`, `serde` off. The text forms are opt-in, as the
  plan's syntax writes them in `with`; integral's `from_str` is on by default,
  but a byte identifier has no obvious text form until `fmt` and the formats are
  chosen together.

- **`Display`** writes the `2N` digits into a `[u8; 2N]` stack buffer, then
  `Formatter::pad`, so width and alignment work and nothing is allocated. The
  buffer becomes a `&str` through `core::str::from_utf8` (its `Err` branch
  returns `fmt::Error` and cannot be taken): `bytes` has no `unsafe_code` key,
  and the check over `2N` ASCII bytes is negligible beside formatting.

- **`FromStr`** decodes `char` by `char` with `char::to_digit(16)` into a
  `[u8; N]`, without allocating. The first character that is not a hex digit is
  reported before the length, so a reported length is always a count of hex
  digits, which are ASCII, and a non-ASCII character is reported whole (`é`, not
  a byte). Then the callbacks run.

- **Errors and messages** (ADR 0035). Two new `Failure` rows whose messages
  never carry the verdict: `Syntax` (`{Type}: text not 24 hex digits`, the
  syntax from `Messages`) and `HexDigit` (`{Type}: character not a hex digit`).
  A callback rejection uses the existing `Value` row
  (`DeviceUid: value rejected by not_zero`). Context is appended after `: `: the
  length found, the character, or the value. `noun` and `message` word them as
  for integral: `noun` replaces `{Type}: value` in the ingress message and
  `{Type}` in the others, `message` the ingress message only. `Syntax` shares
  the subject text `text not` with `Parse`, whose message adds the verdict; it
  is a separate row because a length error is not a validation failure.

- **`error = Name`** keeps the growth in parsing, as integral's split does (ADR
  0035). It needs something to reject, a `valid` callback or `with = from_str`
  (`reject_needless_error`), and generates:
  - **With `valid`:** `Name` is the error of the constructors (`try_from_bytes`,
    `TryFrom`) and holds only `Invalid([u8; N])`, so `Result<Self, Name>` is as
    large as `Result<Self, [u8; N]>` (a test pins it). With `from_str`,
    `FromStr::Err` is the generated `{Type}ParseError`
    (`BytesName::ParseError`): `Length(usize)`, `Digit(char)`, and
    `Invalid([u8; N])`.
  - **Without `valid`, with `from_str`:** parsing is the only thing that
    rejects, so `Name` itself is `FromStr::Err`, with `Length(usize)` and
    `Digit(char)`, and no `{Type}ParseError` is generated. This deviates from
    integral, which rejects `error = Name` without validation although its
    `FromStr` can fail: the plan's own example (`DeviceUid`, no `valid`) must
    report `DeviceUid: text not 24 hex digits: 23` from `FromStr`, and a
    `{Type}ParseError` beside an otherwise empty `Name` would generate a type
    nothing returns.
  - Each derives `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`; has
    `message()` (`const` unless `konst = none`), `Display` (`message()`, `: `,
    the context; `Invalid` appends the bytes in the type's case), and
    `core::error::Error`; and is declared beside the item and re-exported under
    `hide_in`. No `From<Name>` for the parse error: generated code does not need
    it, and `FromStr` builds `Invalid` itself.
  - **The recorded exception to "no `Result` may grow".** The parse error
    carries its context (the length found, the character), so it is larger than
    integral's zero-sized `{Type}ParseError`. Parsing takes a `&str`, and the
    plan asks for that context in the message; the consumer opts in with
    `error = Name`. This follows text's `Reason` precedent (ADR 0035), where the
    error carrying context is the consumer's choice, and it is confined to
    `FromStr`.
  - With `error = ()`, `try_from_bytes` returns the rejected bytes and
    `FromStr::Err` is `()`, as for integral.

- **Serde** (`with = serde`). Human-readable formats get the hex text and read
  it back from `visit_str` (borrowed, no allocation), either case. Other formats
  get the array's own Serde form, a tuple of `N` bytes (serde writes `[u8; N]`
  so for `N` up to 32; typekin writes it for any `N`), so replacing a `[u8; N]`
  field keeps its binary wire format; they also accept a byte string of length
  `N`. Every path validates. Rejections use the messages above with context: the
  length, the character, the text as read (human-readable), or the bytes as hex
  (binary). A tuple or byte string of the wrong length is serde's own
  `invalid_length` error (outside ADR 0035's scope).

- **`#[derive(Default)]`** below the attribute is consumed
  (`zz_lib::take_derive`), as for `text` and integral: typekin generates
  `Default` as zero bytes for any `N` (core's array `Default` stops at 32), and
  it is an error beside `valid`, since zero bytes would skip validation.

- **Unsupported keys** report `` `bytes` does not support `KEY` `` (the new
  `Site::Bytes`, as `packed` does); unknown names stay "unknown attribute",
  unknown flags "unknown flag". A `valid` callback naming a reason
  (`check -> Reason`) is an error at the arrow.

- **Tests.** e2e (`test_bytes.rs`, `fx_bytes.rs`) for construction, traits,
  formatting, parsing, Serde in both forms, messages, and the callbacks on every
  ingress; allocation-free `Display` and `FromStr` through the new
  `allocations_during` counter in `machinery/alloc.rs`, with a negative control
  (`to_string` counts an allocation); `no_std` without `alloc` on stable, Serde
  included, as a case of the existing `no_std_stable` fixture; typekin's
  diagnostics in `src/unit/t_bytes.rs`.

## Rejected alternatives

- **One enum for every fallible result** (the first implementation): it made the
  constructors' `Result` carry `Length(usize)` and `Digit(char)`, growing it
  beyond the rejected bytes for small `N` against ADR 0035.
- **`{Type}ParseError` also without `valid`, beside an empty `Name`.** `Name`
  would have no variant and nothing would return it.
- **Rejecting `error = Name` without `valid`**, as integral does. The plan's
  `DeviceUid` has no `valid` and needs the length and the character from
  `FromStr`; `FromStr::Err = ()` would lose them.
- **`serialize_bytes` for binary formats.** It adds a length prefix in bincode
  and postcard, and differs from the `[u8; N]` field it replaces.
- **`unsafe` `from_utf8_unchecked` in `Display`.** `bytes` has no `unsafe_code`
  key; the safe check costs a few comparisons.
- **A constant length (`[u8; LEN]`)** checked by a generated const assertion.
  Typekin needs the number for its messages at expansion; a literal is the
  simple contract.
- **Friends, `domain`, `refine`, literal macros, `tree`.** Not asked for; the
  keys are rejected with the targeted diagnostic.

## Consequences

- `Key` gains `fmt` and `len`, `Site` gains `Bytes`, `Failure` gains `Syntax`
  and `HexDigit`.
- New example `examples/my_bytes.rs`; its expansion `my_bytes_exp.rs` is a
  placeholder until the expansions are regenerated (PLAN.md L2).
