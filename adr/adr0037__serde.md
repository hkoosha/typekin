# ADR 0037: Serde integration

- Status: Accepted

## Context

A wrapper can have a different storage type, public value and display form. Serializing its storage would make a layout
choice part of the wire format. Deriving deserialization on that storage could also admit a value that the wrapper's
constructor rejects.

## Decision

**Opt in per declaration.** Use `with = serde` for a wrapper or packed record. A flag declaration instead chooses one
`serde` mode for both the enum and the set. The consuming crate supplies a direct `serde` dependency and controls
conditional compilation at the declaration. Serde's derive feature is unnecessary.

In either facet mode the consumer also enables `facet_serde` for shared Serde support. Inline declarations need only the
direct Serde dependency. Enabling a feature does not select types for serialization or change their representation (ADR
0041).

**Encode the public value.** Integral and floating-point wrappers use their raw number, independent of storage. A packed
record uses its canonical integer (ADR 0029), so its fields need no Serde implementations. Text uses a string. Validate
a borrowed slice before copying it and an incoming `String` before converting it to the selected owner. A `&'static str`
wrapper supports serialization only: input data does not supply a static lifetime (ADR 0031).

For flags, `serde = auto` uses names for human-readable formats and raw bits otherwise. `name` and `value` force those
respective forms in both directions. The enum requires one declared name or discriminant. The set accepts the retain
grammar of ADR 0028, such as `Read | Write | 0x8`, or the corresponding integer. Unknown bits survive if the set's
validation permits them. A root mode and a second Serde request on the nested integral wrapper conflict because both
would define the set's representation.

**Deserialize through ordinary validation.** Decoding the right primitive is not proof that it is a valid value. Report
rejection through Serde's custom error with the context appropriate to the failure (ADR 0007). For example, a parse
error can explain why text was rejected without reproducing the input. Distinguish an unknown enum variant, malformed
set text and a well-formed but invalid set. The bits `3` can combine flags `1` and `2` even when the enum rejects `3`.

## Rejected alternatives

- **A Cargo feature that grants Serde implementations.** Feature unification would let another dependency choose which
  types implement the traits. A feature for shared code need not make that decision.
- **User derives or Serde attributes alongside generated implementations.** They can conflict with the chosen
  representation or introduce a path around validation.
- **Independent flags for the three flag encodings.** They invite contradictory choices for one wire format.
- **Inferring an encoding from a marker or friendship protocol.** A capability says nothing about which conversion, if
  any, represents the value on the wire.

## Consequences

Storage optimizations do not change serialized values. A protocol that must use one flag encoding across formats can
select it explicitly. `no_std` consumers choose compatible Serde and allocator settings; reading owned text requires
allocation, and formats control their own buffering.
