# ADR 0037: Serde integration

- Status: Accepted

## Context

An integer-backed type can store a different integer from the one it exposes. Serializing its field would make a storage
optimization a wire-format change. Deserializing directly into that field could also admit a value the constructor
rejects.

## Decision

### What survives a round trip

Suppose a type stores the complement of a number so that zero can represent an absent value. A field-based serializer
would send different bytes as soon as the author adopted that storage choice, even though no caller using `raw()` would
see a change. The stable boundary for serialization is the same logical value a caller observes.

The declaration selects Serde support and owns the wire representation. Cargo features can supply shared code but do not
select participating types or encodings. Serialization describes the public value: a number for a numeric typekin type,
the canonical integer for a packed record (ADR 0029), and the original spelling for text.

A packed record is not an exception. Its integer, including the agreed bit positions, is the value being exchanged.
Serializing the temporary collection of fields instead would invent a second layout and require serialization support on
every field. Conversely, a parsed text denotes the spelling, so replacing it by a canonical rendering of the parsed
result would lose data (ADR 0033).

### Why flags need an encoding choice

The number 3 is compact in a binary packet. In a configuration file, `Read | Write` says which permissions are being
granted. Neither is universally preferable, and some protocols specify an integer even in a human-readable format.

A flag declaration chooses one encoding for both the enum and the set, in both directions. `auto` uses names in
human-readable formats and bits otherwise. A fixed name or integer encoding keeps the same representation across
formats. The set's text grammar can retain unknown bits (ADR 0028).

Choosing an encoding answers how to recover a candidate, not what that candidate means. A receiver may require a single
permission, accept combinations, or forbid one particular combination. A format reader cannot distinguish those
contracts by inspecting the bits.

Deserialization is construction. A value that decodes successfully still has to satisfy the target's rules. For example,
`3` can denote a set of flags `1` and `2` without denoting any enum variant. Serde errors distinguish an unknown
variant, malformed set text and a well-formed set rejected by validation.

### Who selects the contract

The consumer owns both the declaration and its format dependencies. Adding a dependency that itself uses Serde is not
consent to publish a wire format for every local typekin type. This is why making shared serialization code available
and opting one type into serialization are separate decisions.

## Rejected alternatives

- Feature-controlled implementations would let Cargo feature unification select traits for another crate's types.
- User derives or Serde attributes alongside generated implementations could conflict with the encoding or bypass
  validation.
- Independent switches for the flag encodings could select contradictory formats.
- Inference from a marker or friendship would treat a conversion capability as a choice of wire representation.

## Consequences

Storage changes preserve the wire value. Packed fields need no Serde implementations of their own. Reading owned text
requires allocation, but rejection can precede a copy. A static slice can be serialized but not deserialized: the input
need not live for the duration of the program (ADR 0031).
