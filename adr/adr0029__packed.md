# ADR 0029: Packed records

- Status: Accepted

## Context

A page header occupies one `u16` in memory and on the wire. Bits `8..14` hold a version, bit `14` is unused and bit `15`
marks a sealed page. A version of `64` would spill into bit `14` or be truncated to zero. Even with a valid version,
accepting either value for the unused bit would give one header two encodings.

## Decision

### Packing is a property of the value

A packing serializer could give the header the right wire size. But a cache of decoded headers would still hold ordinary
structs, and changing one field of a stored word would require passing through the format. The problem is representing
the header while it is in use, not just transmitting it.

`packed` represents a record as one transparent, fixed-width unsigned integer. Each named field owns an explicit,
nonempty, disjoint bit window numbered from the least significant bit. A boolean occupies one bit and a primitive
integer its full width. Signed fields use their low bits with sign extension on read. Unclaimed bits are zero. This
gives each field tuple one encoding, so raw equality and hashing agree with field equality. Serde carries the integer,
not the named values used for construction (ADR 0037).

The original page-header comparison also showed why the choice could not rest on an assumption that the serializer
disappears. At optimization level 3, unpacking through the prototype Serde format took 22 instructions against 27 for
handwritten shifts and masks. At level 1 it took 157 against 26, counting non-inlined callees. The format could be
competitive, but not consistently across the builds of interest. These are measurements of the alternatives, not of the
generated record (`c49ef40:adr/adr0029__packed.md`).

### What a typed write proves

The tempting way to keep bit 14 clear is to mask the version on every write. That protects its neighbor but turns
version 64 into version 0. If the setter accepts a version without a failure channel, it owes the caller a stronger
property: reading the field back yields the value supplied.

**Fit is a property of the field type.** A six-bit window can hold a `u8`-backed `Version` type with domain `0..=63`,
but not an arbitrary `u8`. An integer-backed type, flag set or nested record needs a compile-time proof that its
published values fit the signed or unsigned window. The window cannot exceed the raw width because the extra bits would
admit redundant encodings. Each record publishes the conservative range from zero through its claimed-bit mask. This can
establish fit in another record, not the validity of arbitrary bits.

### What a raw read still has to establish

A future restriction reserving version 3 illustrates the asymmetry. Every permitted version would still fit in six bits,
so existing typed writes remain lossless. A word from disk could still contain the reserved pattern. A proof about
encoding cannot certify the provenance of that word.

**Fit and validity run in opposite directions.** Fit shows that encoding a valid field preserves its value and its
neighbors. It does not show that every bit pattern decodes to a valid field. Raw input, including deserialized data,
requires valid fields and zero in every unclaimed bit. Getters use checked field construction: an eight-bit window can
hold a nonzero byte, but it can also contain zero. Constant getters therefore depend on constant field validation, while
the fit proof is independent of compiler compatibility settings (ADR 0010).

The separation also determines where trust matters. A fit proof reasons about the published set. It cannot stop a safe
but inaccurate implementation of a publication trait from supplying a larger number. A write of such a number must not
spill into another field.

Typed construction and updates rely on fit without revalidation only for trusted fields (ADR 0026). An unvouched field's
write is confined to its window and the resulting record undergoes validation, with a panic on rejection. The record's
own vouch concerns its publication, not the trustworthiness of its inputs. Optional nonzero storage requires a field
whose published domain excludes zero: disjoint, lossless windows then guarantee a nonzero record. If that field is
unvouched, the validation above also rejects a zero. Raw input independently excludes zero in that representation.

## Rejected alternatives

- **An ordinary struct with a Serde packing format.** It leaves memory unpacked, moves fit errors to runtime and
  requires a separate layout description because Serde carries neither bit positions nor widths.

- **Sequential widths, target-sized storage or inferred offsets.** Reordering fields, changing target or widening a
  domain could silently change the encoding. An unsigned container keeps signedness local to fields.

- **Retained gaps or truncated oversized fields.** Gaps give equal fields unequal representations. Truncation changes
  the value. Confining an untrusted write is not a substitute for a fit proof.

- **Arbitrary field codecs or record-wide predicates.** A codec can lose information or overflow its window; a
  cross-field predicate can reject a combination of valid fields. Neither supports infallible packing from proven field
  values. A specialized field type can expose its encoded bits as its raw value instead.

- **Separate fit constants and read methods on every field type.** These reserve names and duplicate the proof interface
  for conversions.

- **An unchecked public field constructor for getters.** Hiding it from documentation does not prevent safe callers from
  forging invalid values.

- **Inferred `NonZero` storage.** Representation selection precedes evaluation of field domains.

- **Float fields.** Floats break two packed invariants that assume integer fields:
  1. **Raw `Eq`/`Hash` must match field equality.** Every record is one canonical integer, so raw equality and hashing
     agree with field equality. Floats break this in both directions. `-0.0 == +0.0` but their bits differ, so raw
     equality calls two equal records unequal. `NaN != NaN` but a NaN's bits equal themselves, so raw equality calls two
     unequal records equal. Different NaN payloads add more encodings for one value. Derived `Eq`/`Hash` on the backing
     integer would then be wrong. `normalized_float` storage (it stores `-0.0` as `+0.0`) does nothing for NaN.
  2. **The fit proof uses integer domains.** A field of a typekin type gets a compile-time window check from
     `typekin-proof`, run over the field type's `IntKin` domain. A float domain is not an integer interval over its
     bits. For example, `0.0..=1.0` as `f32` is the bits `0x0000_0000..=0x3F80_0000`, plus `0x8000_0000` for `-0.0`. A
     float domain also cannot be narrowed into a smaller window: an `f32` always needs all 32 bits. So a float field
     gains nothing from a fit proof, and the integer proof machinery would need a float mapping.
  3. **Bit windows mean integer semantics.** Windows use low bits, with sign extension on read for signed fields. A
     float cut down to fewer bits is not a float. Only a full-width float would make sense, and that brings back reason
     1.

  A user can store `f.to_bits()` in a `u32` window, or use a typekin type whose raw value is its encoded bits.

## Consequences

Field order and domain changes within a window leave the layout stable. A field can be read or replaced directly without
a serializer. A getter may still incur a validation check, and an opaque field may need its full raw width.
