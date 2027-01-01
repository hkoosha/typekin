# ADR 0031: Text ownership determines capabilities

- Status: Accepted

## Context

A protocol name embedded in a program can live for the entire program without an allocation. A name read from a request
cannot borrow the request buffer for that long. Treating both as interchangeable strings would hide either an allocation
or a lifetime requirement.

## Decision

### A common view does not imply a common owner

A protocol name is a useful example precisely because all four representations compare the same way. Their differences
appear when the caller clones the name, retains it beyond a request, or tries to edit it. Hiding those differences
behind a single string-like API would make an apparently cheap operation depend on where this particular value came
from.

The field type fixes ownership for the whole type. All owners expose the same spelling as `str` (ADR 0030), but the type
offers only operations its owner can support without changing ownership implicitly.

A growable buffer can reuse spare capacity. A fixed slice need not carry that capacity, and copying a shared handle need
not duplicate its bytes. Supporting a growable edit on a shared slice would require deciding when to detach it and who
pays for a new buffer. Even a unique allocation does not turn a fixed slice into a growable owner.

Only `String` has a growable buffer for consuming edits. A `Box<str>` owns a fixed slice and an `Arc<str>` shares one.
Neither supports edits, even under unique ownership. All three can acquire text from a short-lived input. A
`&'static str`-backed type instead copies a reference and can return it independently of the value's lifetime. An owned
string cannot supply that reference.

### Why ownership matters to a validator

A request containing exactly `"tcp"` can satisfy every membership check on a protocol name. None of those checks
lengthens the lifetime of the request. This is why a static name can be serialized as easily as any other name but
cannot generally be obtained by deserializing a request. The same issue arises in conversions where the source type,
rather than a borrowed slice, hides the lifetime of its contents.

The owner is part of the published text domain (ADR 0026). A conversion between text-backed types can therefore rule out
an impossible lifetime at compile time even across a private field. It moves a matching owner and otherwise converts the
storage, copying bytes when necessary.

This is a proof about availability of the storage, separate from a proof about its contents. Once the storage conversion
is possible, moving a string or copying it into another owner preserves the spelling, so facts about length and
characters remain useful (ADR 0025).

## Rejected alternatives

- `Cow<'static, str>` would make ownership and its costs depend on the individual value.
- A general `&'a str` would carry a lifetime parameter through the type and its conversions.
- Leaking owned input for a static borrow would turn ordinary conversion into permanent allocation.
- Serde's reference-counting support for `Arc<str>` would add a dependency feature without preserving sharing on the
  wire.
- Per-type numeric owner tags would require an agreement on numbering outside the shared domain type.

## Consequences

Changing the field type changes the public API. It can also change which operations are constant on a given compiler
(ADR 0010). Reading a string needs only a borrow; fallible construction also has to dispose of the owner on rejection. A
literal in the source becomes a constant only as a `&'static str`-backed type: no other owner can hold its bytes without
an allocation, so `lit!` does not accept them (ADR 0034).
