# ADR 0029: Packed records

- Status: Accepted (implemented); the 2026-12-17 revision (fields read through `IntKin`, engines in `typekin-proof`, the
  facet by default): Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-14: unvouched wrapper fields masked and validated; 2026-12-15:
  `unsafe_code` accepted; 2026-12-17: field domains read through `IntKin`, field reads per expansion mode, `external` on, the
  `unsafe_code` default per crate)
- Related: `typekin-macros/src/packed.rs` (`Cfg`, `Maker`, `PackedFlag`, `PackedName`, `fit_proof`, `non_zero_proof`,
  `integral_cfg`, `reject_integral_flags`), `typekin-macros/src/integral/maker.rs` (`ekran_with`),
  `typekin-macros/examples/my_packed.rs`, `typekin-macros/src/ztests/e2e/test_packed.rs`,
  `typekin-macros/src/ztests/e2e/test_packed_asm.rs`, `typekin-macros/src/ztests/e2e/asm_case_packed.rs`,
  `typekin-macros/src/ztests/unit/t_packed.rs`; ADR 0007, ADR 0010, ADR 0011, ADR 0013, ADR 0014, ADR 0023, ADR 0024,
  ADR 0026, ADR 0028, ADR 0037, ADR 0038, ADR 0040, ADR 0041

## Context

Records such as a page header pack several small fields into one integer. Written by hand, each field is a shift and a
mask, nothing checks that a value fits its bits, and the field types lose their invariants at the boundary. A consumer
who already uses Serde could instead derive `Serialize`/`Deserialize` on a plain struct and let a bit-packing data
format turn it into an integer; the concerns with that were the Serde dependency and the performance cost.

Options:

- **A. Hand-rolled (`packed`)**: the record's storage is the packed integer; typekin generates the shifts, masks, and
  proofs.
- **B. Serde format**: the record is an ordinary struct; a bit-packing `Serializer`/`Deserializer` converts it to and
  from an integer at the boundary.

## Decision

Bit packing is hand-rolled in `#[typekin::packed]` (option A). Serde stays an encoding layered on the packed type
through `with = serde` (ADR 0037); typekin does not implement packing as a Serde data format and does not depend on
Serde for it.

``` rust
#[typekin::integral(domain = 1..)]
pub struct PageId(u8);

#[typekin::integral(domain = ..64)]
pub struct Version(u8);

#[typekin::bitflag(repr = u8)]
pub enum PageState {
    Dirty = 0b01,
    Pinned = 0b10,
}

#[typekin::packed(repr = u32, with = non_zero)]
pub struct PageHeader {
    /// Page number; 0 is reserved.
    #[bits(24..32)]
    pub id: PageId,
    #[bits(16..24)]
    pub state: PageStateValue,
    #[bits(10..16)] // 6 bits: `..64` is proven to fit.
    pub version: Version,
    #[bit(9)]
    pub sealed: bool,
    // Bit 8 is unclaimed: always zero.
    #[bits(0..8)]
    pub data: u8,
}
```

### The record and its windows

- The item is a non-generic struct with at least one named field. It becomes a `#[repr(transparent)]` tuple struct over
  `repr`, which is required and an unsigned fixed-width type: `u8`, `u16`, `u32`, `u64`, or `u128`. A signed `repr` and
  `usize` are errors: the layout must not depend on sign or target.
- Each field takes exactly one window, `#[bits(LO..HI)]`, `#[bits(LO..=HI)]`, or `#[bit(N)]`, bit 0 being the least
  significant. Empty windows, windows past `repr`'s width, and overlapping windows (named both) are errors. A field
  keeps its doc comments and its visibility, which its accessors take; any other field attribute (a derive, `serde`) is
  an error, since the struct is rewritten and it would not apply.
- A field is `bool` (exactly one bit, `#[bit(N)]` or a one-bit `#[bits(..)]`), a fixed-width primitive integer (exactly
  its own width; `usize`/`isize` are errors), or a typekin integer type: an integral wrapper, a bitflag value type, or
  another packed record, in any window that provably holds it. Floats and text are errors (float fields stay out of
  scope although float types publish domains since 2026-12-17; ADR 0004).
- **Unclaimed bits are always zero.** The representation is canonical, so `PartialEq`, `Eq`, and `Hash` compare the raw
  value, and raw equality is field equality.
- Encodings are a closed set of typekin built-ins; the only one is the natural encoding: a window holds the low bits of
  the field's raw value, and signed raw types are sign-extended on read. There are no user codecs.

### Construction and access

- `make` takes the generated `{Type}Values` struct (named arguments; `value_name = Name` renames it), `fields()` returns
  it, and every field gets a getter and a `with_{field}` setter. A field whose name collides with a generated function
  (`raw`, `try_make`, `make`, `fields`, a setter) is an error.
- **`make` and `with_*` never validate vouched fields.** Every field value is already valid for its type, and each
  wrapper type's values are proven to fit their window, so they build behind a `debug_assert!` of the record's
  validation (`Check::DebugOnly`), through the same safe storage path as every other constructor. Unsigned wrapper
  fields are written without a mask, since their fit is proven; signed ones mask off their sign extension. `make` then
  compiles to the code of the hand-written version.
- **Unvouched wrapper fields** (`unsafe_code = deny`, or a hand-written `IntKin` impl without `unsafe`; the field
  domain's `is_vouched()` is false, ADR 0026) are not trusted to fit: their value is masked to its window on encode, and
  `make` and the setters then validate the record in release builds, panicking with the record's ingress message. Only
  vouched fields count for `with = non_zero` (below).
- **Raw ingress validates** (`try_make`, Serde) through one generated callback, `__typekin_packed_valid`: unclaimed bits
  first, then each wrapper field's `try_make`.
- **Getters re-check.** A wrapper field is read through a `const`-callable check that validates as `try_make` does, and
  the getter panics on `None` with "typekin packed field invariant violated". Where the window implies the domain
  (`Version`), optimization removes the check; otherwise (`PageId`'s `1..` in 8 bits) one compare and a cold,
  unreachable panic remain. The read (revised 2026-12-17, ADR 0041) is, in the stable modes (the default and
  `without = external`), the field type's public API: `match Field::try_make(raw as _) { Ok(it) => Some(it), Err(_) => None }`
  (integer errors are `Copy`, so dropping one in a `const fn` is accepted; checked when implemented); under
  `konst = nightly` the const trait method `IntKin::read(raw) -> Option<Self>`. Until 2026-12-17 it was the field type's
  `within_read`, inherent and then a carrier method behind `__TYPEKIN`.

### Proofs

- Every wrapper field gets a fit proof: a constant that rustc evaluates during `cargo check`. Only rustc knows the
  field's raw type and domain, so the proof reads the field type's published domain
  (`<Field as ::typekin::proof::IntKin>::DOMAIN`: `signed()`, `bits()`, `form()`, `table()`, `no_form()`; ADR 0026) and
  calls `typekin-proof`'s window check, which reuses the shared subset check's first step, the least member outside a
  range, all a window needs; only the `non_zero` proof below calls the whole subset check. The engines are compiled once
  in `typekin-proof` and called in every expansion mode (ADR 0041):
  - a raw type narrower than the window is an error (`window wider than the bits of F`): the representation would stop
    being canonical;
  - a raw type exactly as wide as the window needs no check;
  - a wider raw type's 8-bit table (below 8 bits, where its domain carries one; it is exact), else its form, must lie in
    the window's range as the raw type reads it (signed or unsigned). A value that does not fit fails with the least
    counterexample, never a mask: `Version does not fit bits 10..16 of PageHeader: value needs more than 6 bits: 64`
    (ADR 0007).
  - A field type with neither a form nor a usable table (`valid` callbacks, for one; ADR 0026) fails with its
    `no_form()` reason, so such a field's window must be exactly as wide as its raw type.
- **`with = non_zero`** is opt-in. The record is then stored as `NonZero`, validation also rejects zero, and a constant
  proves that some vouched wrapper field excludes zero, by its table where its domain carries one, else by its form
  (`cannot prove non_zero for Flags: no field vouched for excludes zero`). A record with only `bool` and primitive
  fields is an error at the flag. `try_make`'s unchecked `NonZero` construction never depends on the proof, since
  validation rejects zero; the proof only guarantees that `make` cannot panic.

### Configuration

- Keys: `repr`, `konst`, `value_name`, `error = Name` (the error of `try_make`; ADR 0007), `noun`, `message`,
  `with`/`without`, and `external_path`. The record is hidden like every typekin item, and the re-exports cover the record and
  its values struct (ADR 0013).
- Flags: `debug`, `eq`, `hash`, `values_struct` on (`without = values_struct` removes the struct with `make` and
  `fields`); `external` on (the expansion mode, embedded in the integral core; `without = external` for inline mode, ADR 0041; until
  2026-12-17 off); `non_zero`, `ord` (needs `eq`; orders by the raw value), and `serde` (the raw integer) off. The item
  may derive `Debug`, `PartialEq`/`Eq`, `Hash`, or `PartialOrd`/`Ord` itself only where typekin's flag is off;
  `#[repr]`, `Clone`, and `Copy` are always typekin's.
- `unsafe_code = allow | deny` (default from the crate's manifest, ADR 0011) decides only whether the record vouches for
  its published domain (U8, ADR 0011, ADR 0026), the one `unsafe` a record writes (`vouched()` in its `IntKin` impl);
  under `deny` its domain is unvouched and it is usable under `#![forbid(unsafe_code)]`. A key a record does not use is
  an error, "`packed` does not support `KEY`", `overlay` included (so no `checked` or `step`; ADR 0014), as is every
  integral flag `with` can name.
- **Constness.** `konst = none | stable | nightly`; `read` is an error (ADR 0010). Under `stable` the accessors are
  `const`, so each wrapper field type needs a const `try_make`; a field type declared with `konst = none` needs
  `konst = none` on the record.
- The record's integral core comes from `integral::maker::ekran_with`: `try_make`, `raw()`, the comparisons, `Hash`,
  Serde, and the `IntKin` impl with its published domain, which lets a packed record be a field of another. Its form is
  the hull of its claimed bits, `0..=` their mask, since unclaimed bits are zero, so it fits any window that holds its
  highest claimed bit. It has no `of`, and its raw integer gets no built-in friend capability (`Cfg::primitive` is
  empty; ADR 0024): the raw integer is no field value. Its domain carries no extremes (`min()`, `max()`, `text()`; ADR
  0023). In the facet modes the core implements `Typekin`; everything packed-specific stays generated (ADR 0038, ADR
  0041).

## Evidence

### Hand-rolled vs Serde format

A throwaway crate implemented option B for the `PageHeader` record and compared it against hand-written shifts and masks
(setup, code, and method in the appendix); the hand-written probes are what `packed`'s `make` and accessors are required
to match.

Instructions per probe, including every non-inlined callee, over the number of functions:

+-----------+------------+-------------+--------------+---------------+
| opt-level | pack, hand | pack, Serde | unpack, hand | unpack, Serde |
+===========+============+=============+==============+===============+
| 0         | 24 / 2     | 471 / 20    | 84 / 4       | 1174 / 54     |
+-----------+------------+-------------+--------------+---------------+
| 1         | 14 / 1     | 97 / 2      | 26 / 1       | 157 / 2       |
+-----------+------------+-------------+--------------+---------------+
| 2         | 14 / 1     | 19 / 1      | 24 / 1       | 19 / 1        |
+-----------+------------+-------------+--------------+---------------+
| 3         | 14 / 1     | 19 / 1      | 27 / 1       | 22 / 1        |
+-----------+------------+-------------+--------------+---------------+
| s         | 14 / 1     | 80 / 3      | 26 / 1       | 173 / 6       |
+-----------+------------+-------------+--------------+---------------+
| z         | 14 / 1     | 94 / 6      | 26 / 1       | 187 / 10      |
+-----------+------------+-------------+--------------+---------------+

Best case for option B, with `#[inline(always)]` on every method of the format (opt-levels 2 and 3 unchanged):

+-----------+-------------+---------------+
| opt-level | pack, Serde | unpack, Serde |
+===========+=============+===============+
| 1         | 97 / 2      | 157 / 2       |
+-----------+-------------+---------------+
| s         | 94 / 2      | 149 / 3       |
+-----------+-------------+---------------+
| z         | 82 / 3      | 147 / 5       |
+-----------+-------------+---------------+

Findings:

- At opt-levels 2 and 3 the Serde path folds to straight-line code. Unpacking is equivalent to the hand-written version.
  Packing adds exactly one check, `cmp eax, 63; ja`, and an error return: Serde passes `serialize_u8(v)` and cannot know
  that `Version` is below 64.
- At opt-levels 1, s, and z calls remain even in the best case. At opt-level z the functions left out of line are
  serde_derive's `PageHeader::serialize` and `PageHeader::deserialize` and serde_core's `<u8 as Serialize>::serialize`,
  `<u8 as Deserialize>::deserialize`, `<bool as Deserialize>::deserialize`, and `SeqAccess::next_element`. A format
  author cannot annotate those.
- Typekin's erasure contract requires a match with hand-written code at opt-levels 1, 2, 3, and s (ADR 0040); option B
  fails at 1 and s.

+-----------------------------+----------------------------------------+-------------------------------------+
| Property                    | A: `packed`                            | B: Serde format                     |
+=============================+========================================+=====================================+
| In-memory value             | the packed `uN`                        | the unpacked struct                 |
+-----------------------------+----------------------------------------+-------------------------------------+
| Bit positions               | `#[bits(..)]` / `#[bit(..)]` per field | outside Serde's data model          |
+-----------------------------+----------------------------------------+-------------------------------------+
| Narrow field fits window    | compile-time proof, infallible `make`  | runtime check, fallible packing     |
+-----------------------------+----------------------------------------+-------------------------------------+
| Read one field              | shift and mask                         | decode the whole record             |
+-----------------------------+----------------------------------------+-------------------------------------+
| Update one field            | clear and or, infallible               | decode, modify, re-encode, fallible |
+-----------------------------+----------------------------------------+-------------------------------------+
| What the packer sees        | the field's bits                       | the field's Serde representation    |
+-----------------------------+----------------------------------------+-------------------------------------+
| Dependencies                | none                                   | `serde` with `derive`               |
+-----------------------------+----------------------------------------+-------------------------------------+
| Erasure at opt-levels 1 / s | required by the asm fixtures           | not achieved                        |
+-----------------------------+----------------------------------------+-------------------------------------+

- **In-memory value**: only option A gives `size_of` of the integer, the `Option` niche with `with = non_zero`, raw
  `Eq`/`Hash`, atomics on the record, and arrays at the integer's size.
- **Bit positions**: Serde's data model carries field names and order, not widths or positions. The layout has to live
  beside the struct. A table keyed by field order silently moves bits when fields are reordered (see "Sequential widths"
  below); the alternatives are per-field `serialize_with` adapters or magic newtype names.
- **What the packer sees**: `Serializer::is_human_readable` defaults to `true`, so a bitflag value field with
  `serde = auto` emits text such as `"Dirty | Pinned"` into a bit packer unless the format overrides it. Every typekin
  wrapper field also needs `with = serde`.
- **Dependencies**: `serde_derive` builds on syn, quote, and proc-macro2, which typekin's build graph already contains,
  so the added compile cost is mostly Serde itself. Typekin's `with = serde` needs `serde` without its `derive` feature.

### Assembly of the implemented record

`test_packed_asm.rs` compares the record's probes with hand-written shifts and masks (ADR 0040); a getter whose window
does not imply its domain keeps its check (`checked_getter_keeps_check_*`).

## Rejected alternatives

- **Packing as a Serde data format (option B).** Fit errors move to runtime, the in-memory value is the unpacked struct,
  bit positions live outside Serde's data model, the packer sees each field's Serde representation, and calls remain at
  opt-levels 1 and s (Evidence). It remains a reasonable consumer-side choice when a record only crosses an I/O
  boundary, an unpacked in-memory value is acceptable, and fit errors may surface at runtime; typekin does not provide
  one.
- **Tuple struct plus a `field = [...]` list.** "Loses field docs and per-field visibility."
- **Sequential widths.** "Reordering fields would silently change the layout"; explicit ranges also "match wire-format
  specs".
- **Positional `make(a, b, c)`.** The values struct gives "named arguments at the call site; no swapped same-typed
  arguments".
- **The name `{Type}Fields` (`fields_name`, `without = fields_struct`).** Renamed to `{Type}Values` in `13703fb`; no
  reason recorded. A packed-only `values_name` key was replaced in `42b03b9` ("config surface") by the `value_name` key
  bitflag also uses; no further reason was recorded.
- **A public hidden unchecked constructor on field types, making getters free.** "Any code could call it, breaking the
  field type's invariant." The cost, one compare and a cold panic for fields whose domain the window does not imply, is
  accepted and documented.
- **Retaining unclaimed bits.** "Two records with equal fields could compare unequal." It could return later as an
  explicit `gaps = retain`.
- **Inferring `non_zero` storage.** The storage type is chosen at expansion, and the proof needs rustc.
- **Signed `repr` or `usize`.** "Layout must not depend on sign or target."
- **Record-level `domain`/`valid`.** "It would make `make`/`with_*` fallible."
- **Other integral keys on records (`friend`, math, operators, …).** Rejected with "`packed` does not support `KEY`".
- **User `encode`/`decode` per field.** "Typekin cannot see into a codec": no fit proof, so `make`/`with_*` would need
  runtime checks; a non-injective `decode` makes raw `Eq`/`Hash` disagree with the fields; asm fixtures could not back
  the zero-cost claims. Exotic encodings (BCD, Gray, sign-magnitude) should be field types whose raw value is the bit
  pattern.
- **Truncating or masking oversized values.** "Silently changes data"; a compile error instead.
- **An `offset` encoding with K inferred from the domain minimum.** "A domain change would otherwise move the wire
  encoding", the same argument as for sequential widths; K would have to be explicit. `offset` on `bool`, bitflag
  values, and nested packed records would make no sense: they are "bit patterns, not numbers".
- **A `scale` encoding.** Deferred. If added, offset applies before scale. Open issues: wrap collisions, folding the
  `%s` re-check, the signed definition.
- **Reading fields through published `WITHIN_*` items and a `within_read` method, inherent and then on the carrier
  behind `__TYPEKIN`** (until 2026-12-17; superseded). An item on every field type, untyped per-item data, and trust
  from a separate annotation; the field type's domain through `IntKin` carries data and trust in one typed value, and
  the read uses the public `try_make` (stable modes) or a const trait method (`konst = nightly`).

## Consequences

- Packing adds no runtime or build dependency; consumers without Serde pay nothing. Typekin owns the bit-layout
  generator, its proofs, and its tests; nothing is reused from the Serde ecosystem.
- Packed records keep the erasure guarantee at every checked opt-level, and a field that may not fit its window is a
  compile error.
- Getters of fields whose domain the window does not imply keep a branch.
- Layout is stable under field reordering and domain edits, at the cost of explicit bit ranges.
- `packed` decides the in-memory layout and Serde the encoding; they meet through `with = serde` on the record: the raw
  integer. A field-wise or auto Serde mode, which decodes each field through its own `Deserialize` and builds the record
  through the infallible `make`, remains open.

## Appendix: the Serde-format experiment

### Setup

- x86-64 Linux, `rustc 1.101.0-nightly (708c94ef0 2026-11-03)`, edition 2024.

- `serde`, `serde_core`, and `serde_derive` 1.0.229; `serde` with `derive`.

- Assembly per opt-level `L`:

  ``` sh
  cargo +nightly rustc --offline --release --lib --target-dir target/oL -- \
    --emit=asm -Copt-level=L -Cllvm-args=-x86-asm-syntax=intel
  ```

- Count: the probe's instructions plus those of every function in the same assembly file it references, transitively;
  labels and directives excluded.

- A unit test checked that both pairs of probes agree on the raw values `0`, `0x0100_0000`, `0x0100_0100`,
  `0xFFFF_FEFF`, `0x1234_5678 & !(1 << 8)`, and `0x8000_0200`.

### Format

`Error` is a zero-sized type implementing `ser::Error` and `de::Error` that discards messages, which favors option B:
error paths never allocate.

``` rust
/// (lowest bit, width) per field, in declaration order.
pub trait Layout {
    const WINDOWS: &'static [(u32, u32)];
    const CLAIMED: u32;
}

impl<L: Layout> Packer<L> {
    #[inline(always)]
    fn put(&mut self, value: u32, bits: u32) -> Result<(), Error> {
        let Some(&(lo, width)) = L::WINDOWS.get(self.index) else {
            return Err(Error);
        };
        self.index += 1;
        if width < bits && (value >> width) != 0 {
            return Err(Error); // does not fit: runtime, not compile time
        }
        self.acc |= value << lo;
        Ok(())
    }
}

impl<L: Layout> Unpacker<L> {
    #[inline(always)]
    fn take(&mut self, bits: u32) -> Result<u32, Error> {
        let Some(&(lo, width)) = L::WINDOWS.get(self.index) else {
            return Err(Error);
        };
        self.index += 1;
        if width > bits {
            return Err(Error);
        }
        let mask = if width == 32 { !0 } else { (1u32 << width) - 1 };
        Ok((self.raw >> lo) & mask)
    }
}
```

- `&mut Packer<L>` accepts only `serialize_struct`. Its `serialize_field` hands each value to a field serializer whose
  `serialize_bool`, `serialize_u8`, `serialize_u16`, and `serialize_u32` call `put` with 1, 8, 16, and 32 bits and whose
  `serialize_newtype_struct` forwards. Every other data-model method returns `Err(Error)` (`ser::Impossible` for
  compound types).
- `&mut Unpacker<L>` implements `deserialize_struct` as `visitor.visit_seq(self)`. Its `next_element_seed` returns
  `None` after the last window and otherwise deserializes through a field deserializer whose `deserialize_bool`,
  `deserialize_u8`, `deserialize_u16`, and `deserialize_u32` call `take` and the matching `visit_*`. Everything else
  forwards to a `deserialize_any` that returns `Err(Error)`.
- `to_u32::<L, T: Serialize>` serializes and requires every window to be used.
  `from_u32::<L, T: for<'de> Deserialize<'de>>` rejects unclaimed bits, deserializes, and requires every window to be
  used.

### Record

`PageId` (`domain = 1..`, `NonZeroU8` storage) and `Version` (`domain = ..64`) implement Serde by hand with
`#[inline(always)]`, as typekin's `with = serde` does: serialize the raw `u8`; deserialize a `u8`, then validate
(`!= 0`, `< 64`) and fail with `custom("invalid value")`. `state` is a plain `u8`.

``` rust
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PageHeader {
    pub id: PageId,       // 24..32
    pub state: u8,        // 16..24
    pub version: Version, // 10..16
    pub sealed: bool,     // 9
    pub data: u8,         // 0..8
}

pub struct PageHeaderLayout;

impl Layout for PageHeaderLayout {
    const WINDOWS: &'static [(u32, u32)] =
        &[(24, 8), (16, 8), (10, 6), (9, 1), (0, 8)];
    const CLAIMED: u32 = !(1 << 8);
}
```

### Probes

``` rust
#[unsafe(no_mangle)]
#[inline(never)]
pub fn pack_serde(h: &PageHeader) -> Result<u32, Error> {
    to_u32::<PageHeaderLayout, _>(h)
}

/// What a proven `packed::make` amounts to: no check, infallible.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn pack_hand(h: &PageHeader) -> u32 {
    (h.id.0.get() as u32) << 24
        | (h.state as u32) << 16
        | (h.version.0 as u32) << 10
        | (h.sealed as u32) << 9
        | h.data as u32
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn unpack_serde(raw: u32) -> Result<PageHeader, Error> {
    from_u32::<PageHeaderLayout, _>(raw)
}

/// What `packed::try_make` followed by `fields()` amounts to.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn unpack_hand(raw: u32) -> Option<PageHeader> {
    if raw & (1 << 8) != 0 {
        return None;
    }
    let id = PageId(NonZeroU8::new((raw >> 24) as u8)?);
    Some(PageHeader {
        id,
        state: (raw >> 16) as u8,
        version: Version(((raw >> 10) & 0x3f) as u8),
        sealed: (raw >> 9) & 1 != 0,
        data: raw as u8,
    })
}
```
