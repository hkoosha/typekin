# ADR 0030: Text model

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-10)
- Related: `typekin-macros/src/text/maker.rs` (`TextMaker`, `make_default`, `make_default_or_panic`,
  `make_typekin_source`), `typekin-macros/src/text/cfg.rs` (`TextValidation`, `TextFlag`, `check_default`),
  `typekin-macros/src/text/methods.rs` (`TextSite`), `typekin-macros/src/zmachinery/zz_lib.rs` (`take_derive`),
  `typekin-macros/src/lib.rs` (`text` docs), `typekin-macros/examples/my_text.rs`,
  `typekin-macros/src/ztests/e2e/test_text.rs`, `typekin-macros/src/ztests/e2e/test_panic_location.rs`, PHILOSOPHY.md
  ("Ownership Is Part of the Capability Model"); ADR 0002, ADR 0007, ADR 0009, ADR 0010, ADR 0011, ADR 0018, ADR 0019,
  ADR 0022, ADR 0024, ADR 0025, ADR 0031, ADR 0032, ADR 0033, ADR 0034, ADR 0038

## Context

`#[typekin::text]` wraps a text with a validation invariant. Any mutable alias to the inner `String` would let callers
break that invariant, and a mutation that can fail has to decide what happens to the value. Which owner holds the text
(`String`, `Box<str>`, `Arc<str>`, `&'static str`) and what each owner can do is ADR 0031; this ADR is what every text
type shares, and the mutation model of a `String` text.

## Decision

### Shape and validation

- The item is a non-generic tuple struct with exactly one field of one of the owners of ADR 0031 ("text does not support
  generic structs").
- Validation is `valid = …` callbacks **or** a literal `domain = {"a", "b"}`, never both: the later key fails with
  `` `valid` and `domain` cannot be used together ``. The declarative constraints (`len`, `chars`, `forbid`, `allow`,
  `case`; ADR 0032) and `parsed = T` (ADR 0033) join the `valid` side: they AND with the callbacks, and `domain`
  excludes them. `valid = []` validates nothing, as no `valid` does.
- Validators take `&str`, so validation needs no ownership transfer and no clone. A callback is `check`, a
  `fn(&str) -> bool`, or `check -> Reason`, a `fn(&str) -> Result<(), Reason>` whose reason the error carries (ADR
  0007). Callbacks run in declaration order; the first rejection decides.
- The literal `domain` uses the set braces of ADR 0002 but keeps its own parser (`zz::set`); it never goes through the
  integral range and expression grammar. A duplicated literal is an error ("duplicated text literal"); `domain = {}`
  admits nothing. Failure messages write the set with each member in `str`'s `Debug` form
  (`Proto: value not in {"tcp", "udp"}`, ADR 0007).
- Rustdoc on `typekin::text` warns that text is not an enum replacement: a `domain` of literals still stores a string,
  is not `Copy` (except a `&'static str` text), compares strings in `match`, and a typo in a match arm compiles. Use an
  enum for a known set of values; Serde can still read and write it as a string.

### No mutable escape hatches

- No `DerefMut`, `AsMut<str>`, `as_mut_str`, `&mut String`, `drain`, or any other guard API, whatever the owner. Reads
  only: `as_str`, `as_bytes`, `len`, `is_empty`, `raw()` (ADR 0018), `Deref<Target = str>`, `AsRef<str>`, `AsRef<[u8]>`,
  and `Borrow<str>`.
- `PartialEq`, `Eq`, `PartialOrd`, and `Ord` with itself compare `as_str` and are always generated; `Debug`, `Hash`, and
  `Display` (on by default for text) are ADR 0019's.

### Mutation (a `String` text)

- The base mutation is `map(self, FnOnce(&mut String)) -> Result<Self, Error>`: it consumes `self`, mutates the owned
  `String`, and revalidates through `try_make`. `Error` is `try_make`'s: `()` or the type's `error = Name` (ADR 0007).
- The checked edits consume `self` the same way: `try_push`, `try_push_str`, `try_insert`, `try_insert_str`,
  `try_replace_range`, `try_truncate`, `try_clear`, `try_retain`, `try_remove` (`Result<(Self, char), Error>`), and
  `try_pop` (`Result<(Self, Option<char>), Error>`). Each moves the `String` out, calls the `String` method in the
  generated function itself, and validates with `try_make`. The call is never inside `map`'s closure, so an invalid
  index panics at the caller's location (`#[track_caller]`, `test_panic_location.rs`).
- On failure the candidate is dropped: no clone, no rollback, and the original is gone. If a `map` closure panics, the
  consumed value is dropped.
- `Add<&str>` appends through `map` and panics on a rejected result: `{Type}: text addition result {verdict}`
  (`Name: text addition result rejected by is_name`).
- `String`'s own operations still panic on an index out of bounds or inside a character, with `String`'s message:
  typekin checks its validation and leaves `String`'s own checks to `String` (ADR 0009).
- The edits and reads exist exactly as far as the owner has them (ADR 0031); there is no flag per method (ADR 0022).
  Under `with = rt` the runtime's traits provide them (ADR 0038).

### Construction and conversions

- `try_make(owner) -> Result<Self, Error>` is the ingress; `try_from_str`, `FromStr`, and `Deserialize` build the owner
  from a `&str` or a `String` and call it (ADR 0031). `into_inner` gives the owner back, and so does
  `From<Type> for Owner`.
- Without validation, `From<Owner>` and, for an owner built from a `&str`, `From<&str>` are infallible. With validation
  neither exists.
- `std = true` (default) names `String`, `Vec`, `Box`, and `Arc` through `::std`; `std = false` through `::alloc`, which
  works in a `no_std` consumer with `extern crate alloc`.
- Text allocates only when the underlying `String` operation does: `try_from_str` and `From<&str>` call `String::from`,
  and `map` and the pushes may reallocate.

### `Default` and `EMPTY`

- A `#[derive(Default)]` written below the attribute (bare, or by its `core`/`std` path) is consumed
  (`zz_lib::take_derive`): left to rustc, the derive would build `""` inside the hidden module without validation.
  Typekin generates `Default` as the owner's empty text without a runtime check, and `pub const EMPTY: Self` where the
  empty text is a constant (ADR 0031: a `String` or a `&'static str`; no allocation). A derive above the attribute runs
  before typekin and is not seen.
- It is decided at expansion: accepted without validation, with a `domain` holding `""`, or with constraints whose `len`
  admits `""` (ADR 0032); an error at `Default` otherwise:
  - a domain without `""`: "`Default` builds "", which the domain does not admit; add "" to the domain or remove
    `Default`";
  - `valid` callbacks, whose answer for `""` typekin cannot know: "`Default` cannot be derived with a `valid` callback;
    use `with = default_or_panic` for a `Default` that panics when validation rejects "", or implement `Default` by
    hand"; `parsed` gets the same error, worded for it (ADR 0033).
- `with = default_or_panic` (off by default) is the opt-in for callbacks and `parsed`: `Default` runs them on `""`
  inline and builds the empty text, or panics with `{Type}: default value {verdict}`. It has no `EMPTY`, which could not
  run them. The name states the panic, as `_or_panic` does elsewhere. It is an error beside `#[derive(Default)]`,
  without callbacks or `parsed` (typekin decides `""` at expansion: the derive is the answer), and where the domain or
  `len` rejects `""` (it would always panic). Integral and float have the same pair, building the primitive's zero (ADR
  0018).
- Every generated `Default` is a `const impl` under `konst = nightly` (the caller enables `const_default`), where the
  owner's empty text is a constant (ADR 0010, ADR 0031). Its check is written inline, never through `try_make`, so its
  constness depends on nothing else.

### Friends and `unsafe`

- Text friends are `Make` only, with a conversion callback returning the target's owner
  (`friend = into_my_tag(MyHeadline<'_>) -> Make`) and the `TextMake` trait behind `of` and `try_of` (ADR 0024); `of`
  panics with `{Type}: friend value {verdict}`. `friend = typekin _(Source) -> Make` converts from another typekin text
  type and skips the validation its published facts imply (ADR 0025).
- Panicking ingress (`+`, friend `of`, `with = default_or_panic`) validates in every build, as `try_make` does (ADR
  0009), so every text value is valid and its published facts hold.
- Text has no `unsafe_code` key: it emits no `unsafe` (ADR 0011).

### Published facts

Every text type publishes documented public constants that `typekin` friends of other text types read (ADR 0025):

- `TEXT_VALUES: Option<&'static [&'static str]>`: its literal domain; `None` without one, and with a visible field,
  which code outside the type can set to any text.
- `TEXT_LENGTH` and `TEXT_CHARS` (ADR 0032), and `TEXT_OWNER` (ADR 0031).

## Rejected alternatives

- **`DerefMut`, `AsMut<str>`, `&mut String`, `drain`.** Each exposes a state that can leave the live wrapper invalid;
  such APIs cannot and must not be generated.
- **Validators taking `String`.** They would require cloning or consume the value being constructed.
- **`Err(String)`, returning the invalid candidate.** For construction it would mirror integral's `Err(raw)`; for
  mutation the original valid value cannot be kept without a clone or rollback, so the meaning is ambiguous (the
  original or the candidate?). User: "It's confusing what's being returned. So no." A separately named recovery API
  returning a concrete rejected-value wrapper may be added; it is not built.
- **Restoring the original on failure.** It needs cloning, allocation, or an operation-specific rollback log.
- **Edits through `map`'s closure.** Implemented first: `try_insert` and the other index edits called `String` inside
  the closure, where `#[track_caller]` does not reach, so an invalid index reported generated code.
- **`valid` and `domain` composed by AND.** The first text design composed them; `184d932` made them exclusive ("Choose
  exactly one validation mode"); no reason was recorded.
- **Text `domain` through the integral range or expression grammar.** Text membership has its own parser so it does not
  disturb integral's, and stays a literal list rather than adopting the expression grammar.
- **`AddAssign` for text.** A transactional `+=` must leave the live wrapper valid after a validation failure or a
  panic, which needs a clone.
- **A validating, panicking `Default` generated for callback types by default.** The user first made it an error ("make
  it an error for types with a callback to have default"), then added the opt-in `default_or_panic`, so the panic is
  never implicit. A hand-written `Default` through `try_make` remains possible.
- **"Text doesn't allocate itself" (README).** Too broad: `try_from_str` and `From<&str>` call `String::from`; `map` and
  the pushes may reallocate.
- **Per-type enforcement levels for text** (`lax`: panicking ingress unchecked in release builds, a `TEXT_LAX` fact that
  `typekin` friends refuse; `strict`: edit indices prechecked with typekin's messages). Rejected with the levels
  themselves (ADR 0009): `lax` would let a text hold a value its facts do not describe, and `String`'s own index panic
  already names the caller's line.

## Consequences

- Every mutation pays a full revalidation, and a failed mutation loses the value. Callers who need the rejected text
  keep their own copy before mutating.
- `+` and friend `of` panic; `map`, the edits, and `try_of` return `Result`.
- A text that should equal a fixed set of names is usually better as an enum; the rustdoc warning says so.
- The generated API cannot stop direct access to a caller-declared public field; keep the field private for an external
  invariant boundary.
