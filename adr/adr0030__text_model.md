# ADR 0030: Text model

- Status: Accepted (implemented); the 2026-12-17 revision (facts published as a `TextDomain` through `TextKin`):
  Accepted (not yet implemented)
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-14: `unsafe_code` decides whether a text type vouches; 2026-12-17: the
  published facts are one `TextDomain` through `TextKin`, in every expansion mode; the `unsafe_code` default per crate)
- Related: `typekin-macros/src/text/maker.rs` (`TextMaker`, `make_default`, `make_default_or_panic`,
  `make_typekin_source`), `typekin-macros/src/text/cfg.rs` (`TextValidation`, `TextFlag`, `check_default`),
  `typekin-macros/src/text/methods.rs` (`TextSite`), `typekin-macros/src/zmachinery/zz_lib.rs` (`take_derive`),
  `typekin-macros/src/lib.rs` (`text` docs), `typekin-macros/examples/my_text.rs`,
  `typekin-macros/src/ztests/e2e/test_text.rs`, `typekin-macros/src/ztests/e2e/test_panic_location.rs`, PHILOSOPHY.md
  ("Ownership Is Part of the Capability Model"); ADR 0002, ADR 0007, ADR 0009, ADR 0010, ADR 0011, ADR 0018, ADR 0019,
  ADR 0022, ADR 0024, ADR 0025, ADR 0031, ADR 0032, ADR 0033, ADR 0034, ADR 0038, ADR 0041;
  `typekin-macros/src/ztests/e2e/test_text_owners.rs` (`allocation`), `xscript/text_bench/bench.py` (see Evidence)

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
- `PartialEq<str>` and `PartialEq<&str>` compare `as_str` with a string slice on the right (`name == "abc"`,
  `name == *slice`) and are always generated. No friend is involved, and a text `Rel` friend stays an error. The
  mirrored `PartialEq<Text>` for `str` and `&str` is not generated: an impl on `str` breaks inference in every crate
  that links the text's, as `with = primitive_left`'s impls on a primitive do (ADR 0024).

### Mutation (a `String` text)

- The base mutation is `map(self, FnOnce(&mut String)) -> Result<Self, Error>`: it consumes `self`, mutates the owned
  `String`, and revalidates through `try_make`. `Error` is `try_make`'s: `()` or the type's `error = Name` (ADR 0007).
- The checked edits consume `self` the same way: `try_push`, `try_push_str`, `try_insert`, `try_insert_str`,
  `try_replace_range`, `try_truncate`, `try_clear`, `try_retain`, `try_remove` (`Result<(Self, char), Error>`), and
  `try_pop` (`Result<(Self, Option<char>), Error>`). Each moves the `String` out, calls the `String` method in the
  generated function itself, and validates as `try_make` does. The call is never inside `map`'s closure, so an invalid
  index panics at the caller's location (`#[track_caller]`, `test_panic_location.rs`). Where the whole validation is
  declarative constraints, `try_push` and `try_push_str` check only the new length and the appended characters, with
  `try_make`'s result and error (ADR 0032).
- On failure the candidate is dropped: no clone, no rollback, and the original is gone. If a `map` closure panics, the
  consumed value is dropped.
- `Add<&str>` appends as `try_push_str` does (through `map` where that rebuilds through `try_make`) and panics on a
  rejected result: `{Type}: text addition result {verdict}` (`Name: text addition result rejected by is_name`).
- `String`'s own operations still panic on an index out of bounds or inside a character, with `String`'s message:
  typekin checks its validation and leaves `String`'s own checks to `String` (ADR 0009).
- The edits and reads exist exactly as far as the owner has them (ADR 0031); there is no flag per method (ADR 0022). In
  the runtime modes the runtime's traits provide them (ADR 0038, ADR 0041).

### Construction and conversions

- `try_make(owner) -> Result<Self, Error>` is the ingress. `try_from_str`, `FromStr`, `TryFrom<&str>`,
  `TryFrom<String>`, and `Deserialize` validate first and build the owner after (ADR 0031): a private
  `__typekin_check(&str) -> Result<(), Error>`, `try_make`'s whole validation (which `try_make` runs on its owner's text
  too), reads the borrowed `&str` or the `String`, and only an accepted text is copied into the owner or converted to
  it, so a rejected input allocates nothing. Errors, messages, and their order are `try_make`'s. The two `TryFrom` impls
  have `FromStr`'s error, `try_make`'s. `into_inner` gives the owner back, and so does `From<Type> for Owner`.
- `Deserialize` is a visitor as `String`'s (`deserialize_string`, the same `expecting` and UTF-8 handling of bytes):
  `visit_str` (and so `visit_borrowed_str`) checks the borrowed text, then copies it into the owner; `visit_string`
  checks the `String`, then moves or converts it. A private `__typekin_check_serde` runs the check with the Serde
  messages (ADR 0007, ADR 0032).
- Without validation, `From<Owner>` and, for an owner built from a `&str`, `From<&str>` are infallible. With validation
  neither exists. Where one exists, core's blanket `TryFrom` (with `Infallible`) stands in place of the generated
  `TryFrom` of the same input.
- `std = true` (default) names `String`, `Vec`, `Box`, and `Arc` through `::std`; `std = false` through `::alloc`, which
  works in a `no_std` consumer with `extern crate alloc`.
- Text allocates only when the underlying `String` operation does: `try_from_str` and `From<&str>` call `String::from`
  (`try_from_str` only for an accepted text), and `map` and the pushes may reallocate.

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
- `unsafe_code = allow | deny` (default from the crate's manifest, ADR 0011) decides only whether the text type vouches
  for its published facts (`vouched()` on its `TextDomain`, U8, ADR 0011; ADR 0026): text output has no other `unsafe`.
  Under `deny` it is unvouched, so `typekin` friends of other text types validate it fully (ADR 0025).

### Published facts

Every text type, in every expansion mode (ADR 0041), implements `typekin::proof::TextKin` with
`const DOMAIN: TextDomain<Self>` (ADR 0026), which `typekin` friends of other text types read fully qualified
(`<Source as ::typekin::proof::TextKin>::DOMAIN`, ADR 0025). Revised 2026-12-17; the domain holds:

- `owner()`: the owner tag (ADR 0031), given to `TextDomain::new`;
- `values() -> Option<&'static [&'static str]>`: its literal domain (`with_values`); `None` without one, and with a
  visible field, which code outside the type can set to any text;
- `length()` and `chars()` (`with_length`, `with_chars`; ADR 0032);
- `declaration()`: the literal macro's guard (ADR 0034);
- `is_vouched()`: set only by the `unsafe` builder `vouched()` (above).

A text type with a literal macro also keeps, in the stable modes, the hidden handle `__TYPEKIN` and its carrier for the
literal check and constructor; under `konst = nightly` those are `TextKin`'s const methods (ADR 0034). Until 2026-12-17
the facts were the public constants `TEXT_VALUES`, `TEXT_LENGTH`, `TEXT_CHARS`, and `TEXT_OWNER`, then carrier methods
behind `__TYPEKIN`.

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
- **Public constants `TEXT_VALUES`, `TEXT_LENGTH`, `TEXT_CHARS`, `TEXT_OWNER`, then carrier methods behind `__TYPEKIN`**
  (until 2026-12-17; superseded). Names on every text type colliding with the user's items, a frozen public format, and
  trust from a separate trait; one `TextDomain` through `TextKin` holds the same facts with their trust (ADR 0026).

## Consequences

- Every mutation but an append under declarative constraints (ADR 0032) pays a full revalidation, and a failed mutation
  loses the value. Callers who need the rejected text keep their own copy before mutating.
- `+` and friend `of` panic; `map`, the edits, and `try_of` return `Result`.
- A text that should equal a fixed set of names is usually better as an enum; the rustdoc warning says so.
- The generated API cannot stop direct access to a caller-declared public field; keep the field private for an external
  invariant boundary.

## Evidence

Validating before allocating (gate G19, 2026-12-12) was measured with `xscript/text_bench/bench.py` (its `ingress`
crate), once on a copy of the tree just before the change (`rsync` of the working tree without `target` and `.git`,
label `before`) and once on the change (label `after`); its docstring has the commands. rustc 1.102.0-nightly (cb1dc3302
2026-12-11), x86-64 Linux (`x86_64-unknown-linux-gnu`, AMD Ryzen 9 9950X3D2, 32 threads), the default release profile
(`opt-level = 3`). Allocations count every allocation and reallocation of one call through a counting global allocator;
the input `String` of `TryFrom<String>` is built (with spare capacity) before counting; the Serde probe reads through
`StrDeserializer` with an error that keeps nothing. The time is the best of 7 batches of 100 000 calls.

+--------------------------------------------------------------+-----------------+----------------+
| probe (a text with `len` and `chars`)                        | before          | after          |
+==============================================================+=================+================+
| `try_from_str`, `FromStr`, `TryFrom<&str>`: rejected         | 1 allocation    | 0              |
+--------------------------------------------------------------+-----------------+----------------+
| `TryFrom<String>` into `Box<str>`: rejected                  | 1 reallocation  | 0              |
+--------------------------------------------------------------+-----------------+----------------+
| `Deserialize` from a borrowed `&str`, `Box<str>`: rejected   | 1 allocation    | 0              |
+--------------------------------------------------------------+-----------------+----------------+
| each of them: accepted                                       | 1               | 1              |
+--------------------------------------------------------------+-----------------+----------------+
| `try_from_str` rejecting 4096 bytes at the last one          | 1056.21 ns      | 733.48 ns      |
+--------------------------------------------------------------+-----------------+----------------+

- A rejection now costs only the scan: the copy into a `String` (4096 bytes here) and its free are gone.
- Accepted inputs allocate exactly as before: the owner's one allocation (a `String` or `Box<str>` copy; the shrink of a
  `String` with spare capacity into a `Box<str>`).
- `test_text_owners.rs` (`allocation`) pins the rejected counts at 0 for `try_from_str`, `FromStr`, `TryFrom<&str>`,
  `TryFrom<String>` into `Box<str>` and `Arc<str>`, and `Deserialize` from a `&str` and from a `String`; all but the
  last fail on the code before the change (`Deserialize` already validated a `String` before converting it).
