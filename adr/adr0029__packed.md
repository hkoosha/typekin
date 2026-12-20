# ADR 0029: Packed records

- Status: Accepted

## Context

A page header must occupy one integer in memory and on the wire. Reading or replacing one field should not require
decoding the others. A field update must preserve neighboring fields, and all values of a six-bit version field must be
representable without truncation.

## Decision

`packed` makes a named-field declaration a transparent wrapper over an explicit, fixed-width unsigned integer. Each
field names a nonempty, disjoint window within that integer. Bit zero is the least significant bit. Field visibility and
documentation follow the accessors. Construction takes a named values struct so two fields of the same type cannot be
swapped by argument order.

```rust
#[typekin::integral(domain = ..64)]
pub struct Version(u8);

#[typekin::packed(repr = u16)]
pub struct Header {
    #[bits(8..14)]
    pub version: Version,
    #[bit(15)]
    pub sealed: bool,
    #[bits(0..8)]
    pub data: u8,
}

fn main() {
    let header = Header::try_make(0x8305).unwrap();
    assert_eq!(header.version().raw(), 3);
    let noncanonical = Header::try_make(0xc305); // Unclaimed bit 14 is set.
    assert!(noncanonical.is_err());
}
```

**Canonical encoding.** Store the low bits of each field's raw integer and sign-extend signed fields on read. A boolean
occupies one bit and a primitive integer its full fixed width. Unclaimed bits, such as bit 14 above, must be zero.
Consequently raw equality and hashing agree with the fields. Serde encodes the integer, not the values struct (ADR
0037).

**Field fit.** Integral wrappers, flag sets and nested records publish `IntKin::DOMAIN` (ADR 0026). In every expansion
mode, a compile-time check uses `typekin-proof` to compare this domain with the window's signed or unsigned range. A
window wider than the raw type would admit redundant encodings. Equal widths always fit. A narrower window requires an
exact eight-bit membership table where available or a domain form proving containment. Reject an unprovable fit;
admitting `64` in `Version`, for example, breaks the proof. A record publishes the conservative range from zero through
its claimed-bit mask, sufficient to bound its width when nested, not to validate arbitrary input.

**Trust requirements.** A safe trait implementation can misstate its domain. Only an unsafe vouch permits `make` and
field updates to rely on the proof without release validation. For an unvouched field, mask writes to its window and
validate the resulting record even in release builds, panicking on rejection. The record's own `unsafe_code` policy
controls whether it vouches for its domain (U8 in ADR 0011), not whether it trusts its fields.

Raw input, including deserialization, must pass the gap check and each wrapper's validation. Getters also use checked
field construction. The six-bit window satisfies `Version`'s domain, so the optimizer can eliminate that check. An
eight-bit window alone does not establish that a nonzero byte is valid. Constant accessors require const-callable field
checks because they construct field values. `konst = none` permits runtime access without relaxing the compile-time fit
proof (ADR 0010).

**Nonzero storage.** `with = non_zero` requires a compile-time proof that a vouched field excludes zero, so packing
valid fields cannot produce zero. Raw construction independently rejects zero. Storage safety does not depend on a field
proof about values that have not yet been validated.

## Evidence

In an x86-64 comparison of a five-field `u32` header, hand-written packing used 14 instructions at both `opt-level=1`
and `opt-level=s`. A Serde bit-packing format used 97 and 80 respectively, counting out-of-line callees. At levels `2`
and `3` the format inlined but retained a check for versions above `63` because the serializer receives a byte without
its domain. The measurement excludes the cost of serializing an already packed integer.

## Rejected alternatives

- **Pack an ordinary struct through a Serde format.** It leaves memory unpacked, moves fit errors to runtime and
  requires a separate layout description because Serde carries neither bit positions nor widths.
- **Sequential widths, target-sized storage or inferred offsets.** Reordering fields, changing target or widening a
  domain could silently change the encoding. An unsigned container keeps signedness local to fields.
- **Retain gaps or truncate oversized fields.** The former gives equal fields unequal representations. The latter
  changes data. Containing an untrusted write is not a substitute for the fit proof.
- **Arbitrary field codecs or record-wide predicates.** A codec can lose information or overflow its window; a
  cross-field predicate can reject a combination of valid fields. Neither supports infallible packing from proven field
  values. A specialized field type can expose its encoded bits as its raw value instead.
- **Require each field type to publish separate fit constants and a dedicated read method.** This reserves names on
  every possible field type and duplicates the proof interface needed for ordinary conversions.
- **An unchecked public field constructor for getters.** Hiding it from documentation does not prevent safe callers from
  forging invalid values.
- **Infer `NonZero` storage.** The macro must choose storage before the compiler can evaluate field domains.

## Consequences

Explicit bit positions keep the layout independent of field order and of domain changes that still fit the assigned
windows. Field access operates directly on the stored integer and requires no Serde dependency. A getter may retain a
validation check, and a field with an opaque domain may require its full raw width.
