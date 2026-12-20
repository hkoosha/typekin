# ADR 0031: Text ownership determines capabilities

- Status: Accepted

## Context

An editable buffer, a shared label and a protocol name fixed in the source have different costs and lifetimes. Giving
them identical operations would hide copies, promise impossible borrows or require allocation for constants.

## Decision

The field type selects the owner and therefore the capabilities of a text wrapper. Validation and string semantics stay
the same (ADR 0030).

- `String` owns a growable buffer. Only this owner exposes capacity, consuming edits and conversion into its byte
  vector.
- `Box<str>` owns a fixed slice without spare capacity. `Arc<str>` shares the allocation across clones. Neither offers
  edits, even when an individual value happens to be uniquely owned.
- `&'static str` borrows for the life of the program. The wrapper is `Copy`, and `raw()` returns the static slice rather
  than borrowing from the wrapper as it does for owned text.

The owned forms can copy a short-lived slice or take a `String`. `FromStr` is optional independently of these
conversions. All owners serialize as strings, but only owned text can deserialize arbitrary input. Reject explicit
requests for capabilities the owner cannot provide. Use `alloc` rather than `std` paths with `std = false`.

A `Make` callback returns the target owner. Between typekin texts, move a matching owner and otherwise convert, copying
the bytes if necessary. An owned source can never supply a static borrow. The target checks the owner tag in the
source's `TextKin::DOMAIN` at compile time, since the source field need not be visible at expansion.

Apply the selected compiler baseline to what each operation actually requires (ADR 0010). A constant read needs a
constant borrow. Fallible construction also has to dispose of a rejected owner. A static slice needs no destructor; an
owned buffer can require compiler support for constant destruction even when reading it is already possible. A constant
empty value likewise requires an owner that can represent it without runtime allocation.

## Rejected alternatives

- `Cow<'static, str>` makes the cost of ownership depend on the value and requires distinguishing two cases on reads. A
  separate lifetime parameter for `&'a str` would also make the wrapper and its conversions generic.
- Leaking owned inputs to obtain a static slice turns ordinary conversion into permanent allocation.
- Requiring Serde's reference-counting support for `Arc<str>` adds a dependency feature without preserving sharing in
  the string representation.
- A numeric owner constant on each wrapper requires a separate agreement about tag numbering. A shared typed tag makes
  that agreement part of the domain type (ADR 0026).

## Consequences

Changing the field type changes the public API, not just the layout. In particular, moving from a static slice to an
owned string can preserve compile-time literal validation without preserving constant construction (ADR 0034).
