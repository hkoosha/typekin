# ADR 0030: Validated text and consuming edits

- Status: Accepted

## Context

An edit can invalidate text before it finishes. A closure editing a nonempty name might clear the buffer and then panic.
With a mutable borrow of the wrapper's contents, the caller would still own a name whose spelling violates its contract.
Restoring it would require a record of what changed.

## Decision

### The invariant concerns the spelling

The edit in the example poses two questions: which spellings can become names, and at what point does a buffer have to
satisfy that rule? Keeping the questions separate makes it possible to validate a borrowed input before taking ownership
and to work on an invalid intermediate without exposing an invalid name.

The value of a text wrapper is its exact spelling. Reads and validation borrow `str` independently of the owner (ADR
0031). Equality and ordering compare spellings, with slice equality also available as `name == "abc"`.

A literal domain such as `{"tcp", "udp"}` defines membership completely. Otherwise every declared check has to pass,
with the first failure determining the error. Without checks every spelling is valid. Because validation needs only the
spelling, conversions from `&str` or `String` and deserialization can reject input before copying it or changing its
owner.

For a borrowed input rejected at the last of 4,096 bytes, checking first saved no scanning at all. It still avoided
allocating, copying and freeing a buffer solely to reject it. In the ingress comparison the call went from about 1,056
to 733 ns; accepted inputs still paid for their owner. The benefit comes from the order of work, not from relaxing
validation (`c49ef40:adr/adr0030__text_model.md`).

The empty default is subject to the same rule. A derived default requires proof that the empty string is valid. When
acceptance depends on user code, the alternative is an explicit default that checks on use and can panic.

### Why the caller gives up the old name

An edit that clears the buffer and replaces its contents in place may have destroyed every byte of the original before
validation runs. Returning the original on failure would therefore require saving it even on the successful path.
Returning the buffer instead would give back a different, invalid spelling. An edit guard has the same repair problem if
the closure unwinds before the final check.

An edit consumes the wrapper. The editor has the `String` buffer, not a mutable view into a live wrapper. Only a valid
result becomes a new wrapper. A failed checked edit discards the candidate and returns the construction error;
concatenation with `+` panics on rejection. Neither rejection nor unwinding requires rollback.

Ownership supplies the missing failure behavior: during the edit there is a buffer to drop, but no name to repair. This
is what permits an arbitrary editing closure rather than only operations with cheap inverses.

## Rejected alternatives

- Mutable dereferencing, edit guards or `+=` would leave a live value to repair after a failed or interrupted edit.
- Returning a string on rejection would either require saving the original or give the caller the invalid candidate.
- Callback filters on a literal domain would make a listed spelling insufficient to establish membership.
- Mirrored equality on `str` could change type inference in unrelated comparisons.
- Separate wrapper constants or accessors for validation facts would occupy names and separate the facts from the
  assurance that they hold (ADR 0026).

## Consequences

Successful edits can reuse the allocation. Callers who need the original after rejection have to keep a copy. A literal
domain restricts strings without providing exhaustive matching. A field open to direct writes cannot guarantee even
those restrictions to another wrapper (ADR 0025).
