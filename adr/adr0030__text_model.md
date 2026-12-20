# ADR 0030: Validated text and consuming edits

- Status: Accepted

## Context

A text wrapper must preserve the input spelling and support ordinary string reads. A mutable view could invalidate the
wrapper. An edit that validates its result must also preserve the invariant if validation rejects the candidate or the
edit panics after modifying the buffer.

## Decision

`#[typekin::text]` wraps one text owner in a non-generic tuple struct (ADR 0031). Reads borrow `str`. Equality and
ordering compare the text, not the owner. A wrapper can also compare equal to a string slice on its right, as in
`name == "abc"`.

Validate a borrowed `&str` in one of two ways:

- `domain = {"tcp", "udp"}` lists the complete set of accepted strings. Members must be distinct; `{}` admits nothing.
- Otherwise, require every declared check to pass: length and characters (ADR 0032), parsing (ADR 0033), then `valid`
  callbacks in declaration order. A callback returns `bool` or, with `check -> Reason`, `Result<(), Reason>`. The first
  failure determines the error. Without checks, every string is valid.

`try_make` takes the owner. Conversions and deserialization apply the same checks before copying borrowed input or
converting an incoming `String` to another owner. Reserve infallible input conversions for unrestricted text. Text
friends grant only `Make`: `try_of` returns a result and `of` panics on rejection (ADR 0024).

Only `String` supports edits. `map` consumes the wrapper, lends its buffer to a closure and returns a new wrapper only
if the result validates. Checked edits such as `try_insert` follow the same rule. On rejection, drop the candidate and
return the construction error. If the edit panics, no live wrapper refers to the changed buffer. `+` is a consuming
append that panics on rejection. Validate in every build; leave index and UTF-8 boundary panics to `String` and preserve
the caller's location.

Treat `#[derive(Default)]` under the attribute as a request for the empty string, not permission to bypass checks.
Require proof at expansion that `""` is valid. Also provide `EMPTY` when the owner can represent it as a constant. For
callbacks or parsing, `with = default_or_panic` instead checks `""` on use and provides no `EMPTY`. Reject this opt-in
if a declared constraint already rules out the empty string.

Every mode publishes the owner and guaranteed facts in `TextKin::DOMAIN` (ADR 0026). A visible field permits unchecked
writes, so publish no literal restriction and unrestricted length and characters. Only an unsafe vouch (U8, ADR 0011)
permits friends to skip checks implied by these facts (ADR 0025).

## Evidence

In the G19 allocation measurements, validating borrowed input before copying avoided one allocation per rejection,
including for borrowed Serde input. Checking a `String` with spare capacity before conversion to `Box<str>` avoided one
reallocation per rejection. Allocation counts for accepted inputs were unchanged.

## Rejected alternatives

- Mutable dereferencing, edit guards and `+=` leave a live wrapper to repair if an edit fails or unwinds. Restoring
  arbitrary edits needs a copy or a rollback log. Returning a string on failure also leaves it unclear whether the
  caller gets the original or the rejected candidate.
- Filtering a literal domain with callbacks makes the list unreliable as a statement of membership.
- Mirrored equality implementations on `str` can change type inference even in unrelated downstream code.
- Separate public constants or hidden accessors for each fact occupy names on the wrapper and separate the facts from
  the assurance that they hold.

## Consequences

Callers who need the original after a failed edit must keep a copy. Edits generally recheck the entire text; ADR 0032
explains when an append can skip the prefix. A literal domain still stores and compares strings. Use an enum when
exhaustive matching matters.
