# ADR 0036: Bytes

- Status: Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-10)
- Related: `typekin-macros/src/bytes.rs` (`BytesMaker`, `BytesFlag`, `BytesFmt`, `BytesName`, `array_len`,
  `ITEM_ATTRS`), `typekin-macros/src/zmachinery/zz_hex_bytes.rs` (the hex codec),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`Key::Fmt`, `Site::Bytes`, `Failure::Syntax`, `Failure::HexDigit`,
  `check_attributes`), `typekin-macros/examples/my_bytes.rs`, `typekin-macros/src/ztests/e2e/test_bytes.rs`,
  `typekin-macros/src/ztests/e2e/machinery/alloc.rs` (`allocations_during`),
  `typekin-macros/src/ztests/e2e/fx_no_std.rs`, `typekin-macros/src/ztests/unit/t_bytes.rs`; ADR 0001, ADR 0007, ADR
  0010, ADR 0013, ADR 0018, ADR 0022, ADR 0037, ADR 0038

## Context

Hardware and protocol identifiers (serial numbers, device UIDs, MAC-like values) are `[u8; N]` written as `2N` hex
digits. Integral wrappers cannot hold arrays, and `fmt_hex_lower` forwards to the primitive's `LowerHex`, which is not
fixed-width. Consumers hand-wrote `from_bytes`, `bytes`, a zero-padded hex `Display`, a `FromStr` of exact length that
accepts either case, and Serde through the string.

## Decision

``` rust
const fn not_zero(bytes: &[u8; 12]) -> bool { /* … */ }

#[typekin::bytes(
    fmt = hex_lower,
    valid = not_zero,
    error = DeviceUidError,
    with = [serde, from_str, display],
)]
pub struct DeviceUid([u8; 12]);

#[typekin::bytes(fmt = hex_upper, with = [display, from_str])]
pub struct Mac([u8; 6]);
```

- **An entry point, `#[typekin::bytes(..)]`**, in the flat module `typekin-macros/src/bytes.rs`, shaped like `text`:
  parse the configuration and the item, validate them, emit the item first, then the generated code in a `const _` lint
  scope, and the errors beside the item (ADR 0001). The item and its generated code are hidden in a private module, as
  in every family (ADR 0013).
- **The item** is a non-generic tuple struct with exactly one `[u8; N]` field, `N` an integer literal of at least 1.
  Typekin needs `N` at expansion (the messages say `24 hex digits`; the buffers are `[u8; 2N]`), so a constant path as
  the length is an error asking for the literal. `[u8; 0]` is an error: it identifies nothing. The field states the
  length once; there is no `len` key.
- **`fmt = hex_lower | hex_upper`** (`BytesFmt`, a `Named` table), `hex_lower` by default. It chooses the case written
  by `Debug`, `Display`, human-readable Serde, and the error's appended bytes; reading always accepts either case.
  Base32/64 are left out.
- **Construction and access.** Without `valid`: `from_bytes(bytes) -> Self` and `From<[u8; N]>`. With `valid` callbacks
  (`fn(&[u8; N]) -> bool`, declaration order, all must admit): `try_from_bytes(bytes) -> Result<Self, E>` and
  `TryFrom<[u8; N]>` with the same error; there is then no `from_bytes` (a function never changes its signature, and an
  unchecked constructor would skip validation). `E` is the rejected `[u8; N]` with `error = ()`, as integral's
  `try_make` returns its raw value, and `Name` with `error = Name`. There is no panicking constructor: nothing calls
  one, and `try_from_bytes(..).unwrap()` says what it does. `bytes(&self) -> &[u8; N]`, `raw(self) -> [u8; N]` (by
  value, since the type is `Copy`; ADR 0018), `From<Type> for [u8; N]`, and `AsRef<[u8]>`.
- **Constness** (ADR 0010). `stable` and `nightly` make every inherent function `const`, `try_from_bytes` included, so
  `valid` callbacks must be `const fn` there; `read` leaves `try_from_bytes` alone non-`const`. `nightly` also derives
  `Clone` and the comparisons with `derive_const` and makes the generated `Default` a `const impl`.
- **Traits.** `Copy`, `Clone`, `PartialEq`, and `Eq` always; `PartialOrd`/`Ord` (byte by byte, the array's order) and
  `Hash` by default. `PartialEq` is derived, so constants match as patterns. `Debug` writes `DeviceUid(00a1…)`, the hex
  form in the type's case, through `debug_tuple`. `Copy` is derived before `Clone`, so the derived `Clone` is `*self`
  and the nightly `derive_const(Clone)` does not need a const `Clone` for arrays.
- **Flags** (`BytesFlag`, its own `FlagRow` table): `debug`, `hash`, `ord` on; `display`, `from_str`, `rt`, `serde` off.
  Where `debug`, `hash`, or `ord` is off, the item may write that derive itself (ADR 0022). The item is always
  `#[repr(transparent)]`; its own `#[repr]` is an error. The text forms are opt-in: integral's `from_str` is on by
  default, but a byte identifier has no obvious text form until `fmt` and the formats are chosen together.
- **`Display`** writes the `2N` digits into a `[u8; 2N]` stack buffer, then `Formatter::pad`, so width and alignment
  work and nothing is allocated. The buffer becomes a `&str` through `core::str::from_utf8` (its `Err` branch returns
  `fmt::Error` and cannot be taken).
- **`FromStr`** decodes `char` by `char` with `char::to_digit(16)` into a `[u8; N]`, without allocating. The first
  character that is not a hex digit is reported before the length, so a reported length is always a count of hex digits,
  which are ASCII, and a non-ASCII character is reported whole (`é`, not a byte). Then the callbacks run.
- **Messages** (ADR 0007). Two `Failure` rows whose messages never carry the verdict: `Syntax`
  (`DeviceUid: text not 24 hex digits`) and `HexDigit` (`DeviceUid: character not a hex digit`). A callback rejection
  uses the `Value` row (`DeviceUid: value rejected by not_zero`). Context is appended after `:`: the length found, the
  character, or the value. `noun` replaces `{Type}: value` in the ingress message and `{Type}` in the others, `message`
  the ingress message only. `Syntax` shares the subject text `text not` with `Parse`, whose message adds the verdict; it
  is a separate row because a length error is not a validation failure.
- **`error = Name`** keeps the growth in parsing. It needs something to reject, a `valid` callback or `with = from_str`,
  and generates:
  - **With `valid`:** `Name` is the error of the constructors (`try_from_bytes`, `TryFrom`) and holds only
    `Invalid([u8; N])`, so `Result<Self, Name>` is as large as `Result<Self, [u8; N]>` (a test pins it). With
    `from_str`, `FromStr::Err` is the generated `{Type}ParseError`: `Length(usize)`, `Digit(char)`, and
    `Invalid([u8; N])`.
  - **Without `valid`, with `from_str`:** parsing is the only thing that rejects, so `Name` itself is `FromStr::Err`,
    with `Length(usize)` and `Digit(char)`, and no `{Type}ParseError` is generated. Unlike integral, whose
    `error = Name` needs validation, a `DeviceUid` without `valid` must still report
    `DeviceUid: text not 24 hex digits: 23` from `FromStr`, and a `{Type}ParseError` beside an otherwise empty `Name`
    would be a type nothing returns.
  - Each derives `Clone`, `Copy`, `Debug`, `PartialEq`, and `Eq` (not `Hash`); has `message()` (`const` unless
    `konst = none`), `Display` (`message()`, `:`, the context; `Invalid` appends the bytes in the type's case), and
    `core::error::Error`; and is declared beside the item and re-exported from the hidden module. There is no
    `From<Name>` for the parse error: generated code does not need it, and `FromStr` builds `Invalid` itself.
  - **The recorded exception to "no `Result` may grow".** The parse error carries its context (the length found, the
    character), so it is larger than integral's zero-sized `{Type}ParseError`. Parsing takes a `&str`, the context
    belongs in the message, and the consumer opts in with `error = Name`. This follows text's `Reason` precedent, where
    the error carrying context is the consumer's choice, and it is confined to `FromStr`.
  - With `error = ()`, `try_from_bytes` returns the rejected bytes and `FromStr::Err` is `()`, as for integral.
- **Serde** (`with = serde`; ADR 0037). Human-readable formats get the hex text and read it back from `visit_str`
  (borrowed, no allocation), either case. Other formats get the array's own Serde form, a tuple of `N` bytes (serde
  writes `[u8; N]` so for `N` up to 32; typekin writes it for any `N`), so replacing a `[u8; N]` field keeps its binary
  wire format; they also accept a byte string of length `N`. Every path validates. Rejections use the messages above
  with context: the length, the character, the text as read (human-readable), or the bytes as hex (binary). A tuple or
  byte string of the wrong length is serde's own `invalid_length` error.
- **`#[derive(Default)]`** below the attribute is consumed (`zz_lib::take_derive`), as for `text` and integral: typekin
  generates `Default` as zero bytes for any `N` (core's array `Default` stops at 32), and it is an error beside `valid`,
  since zero bytes would skip validation.
- **Unsupported keys** report `` `bytes` does not support `KEY` `` (`Site::Bytes`, as `packed` does): `domain`,
  `refine`, `friend`, `tree`, `len`, and the rest. Unknown names stay "unknown attribute", unknown flags "unknown flag".
- Under `with = rt` a bytes type implements `HexBytes<N>` (ADR 0038).

## Rejected alternatives

- **One enum for every fallible result** (the first implementation). It made the constructors' `Result` carry
  `Length(usize)` and `Digit(char)`, growing it beyond the rejected bytes for small `N`.
- **`{Type}ParseError` also without `valid`, beside an empty `Name`.** `Name` would have no variant and nothing would
  return it.
- **Rejecting `error = Name` without `valid`**, as integral does. `DeviceUid` has no `valid` and needs the length and
  the character from `FromStr`; `FromStr::Err = ()` would lose them.
- **An optional, redundant `len = N`.** Accepted first as documentation that had to equal the field's length (requiring
  it would make every declaration say the length twice), and removed in `42b03b9` ("config surface"); no further reason
  was recorded.
- **A `repr` flag** (`without = repr`, letting the item write its own `#[repr]`). The transparent layout is part of what
  the wrapper promises, and a switch for one generated item is the surface ADR 0022 rejects.
- **`serialize_bytes` for binary formats.** It adds a length prefix in bincode and postcard, and differs from the
  `[u8; N]` field it replaces.
- **`unsafe` `from_utf8_unchecked` in `Display`.** `bytes` has no `unsafe_code` key; the safe check over `2N` ASCII
  bytes costs a few comparisons beside formatting.
- **A constant length (`[u8; LEN]`)** checked by a generated const assertion. Typekin needs the number for its messages
  at expansion; a literal is the simple contract.
- **Friends, `domain`, `refine`, literal macros, `tree`.** Not asked for; the keys are rejected with the targeted
  diagnostic.

## Consequences

- `test_bytes.rs` covers construction, traits, formatting, parsing, Serde in both forms, messages, and the callbacks on
  every ingress; allocation-free `Display` and `FromStr` are measured with `allocations_during`, with a negative control
  (`to_string` counts an allocation); `no_std` without `alloc` on stable, Serde included, is a case of the `no_std`
  fixture (`fx_no_std.rs`); typekin's diagnostics are in `t_bytes.rs`.
- The example `my_bytes` shows both cases.
