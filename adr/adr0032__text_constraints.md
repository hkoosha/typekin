# ADR 0032: Declarative text constraints

- Status: Accepted

## Context

A device field might allow 16 bytes and forbid NUL. Eight copies of `é` fit; nine do not. A callback can answer yes or
no, but that answer does not say which limit failed or whether a different field accepts every possible value.

## Decision

### What a device limit measures

Counting characters would make nine copies of `é` appear to fit. Applying a forbidden-character rule to the constituent
bytes would create the reverse problem: a byte shared by several UTF-8 encodings could reject unrelated characters.

Declarative text constraints describe a range of UTF-8 byte lengths and a set of allowed Unicode scalar values. The two
units serve different purposes: byte length bounds storage, while a character rule applies to a multibyte character as a
whole.

The same distinction matters in a diagnostic. In `é/`, the forbidden slash is the second character but begins at byte
offset 2. That offset lets the caller locate the offending slice directly. A length failure already follows from the
size of the buffer, without decoding it.

### How restrictions combine

A field may forbid control characters except tab while still requiring a smaller alphabet. Treating the exception as
unconditional permission would admit tab even to a digits-only field. Making an exception local to the prohibition lets
the alphabet and case restrictions retain their ordinary meaning.

The alphabet starts with `chars` or all scalars. `forbid` removes characters except for its `allow` exceptions. `case`
excludes ASCII letters of the opposite case without changing the spelling. An exception for tab can relax a ban on
control characters, but no exception can override `chars` or `case`.

### What can be inferred without rescanning

For a valid private string, appending a character cannot change whether an earlier character was allowed. It can change
the total length. A push can therefore check the new length and the suffix rather than re-reading the entire prefix on
each step. A rule such as “ends in a digit” has no such property merely because a callback accepted the original.

This is also why the starting offset cannot be a caller's assertion. A caller could submit `"bin/"` with offset 4 and
bypass the forbidden slash. An append to a valid wrapper supplies the evidence for skipping a prefix; a pair of integers
describing a slice does not.

Length is checked first. A named character error identifies the first offending scalar and its byte offset. With a
private field, the bounds and alphabet hold even when a parser or callback narrows the accepted set further. A
conversion from a source that vouches for these facts can skip implied constraints but not the target's parser or
callbacks (ADR 0025).

## Rejected alternatives

- Constraints on a literal domain would either exclude a listed member or repeat an existing guarantee.
- Unicode case classes would require larger tables for validation and containment than ASCII case classes.
- Named presets such as `token` would hide the alphabet. A DNS label would also need positional rules.
- A public append check with a caller-supplied offset could exempt an invalid prefix.
- Separate wrapper constants for length and alphabet would split those facts from their trust guarantee.

## Consequences

Appending to a private `String` subject only to these constraints preserves the validity of every old character.
Checking the new total length and just the appended characters avoids quadratic work across repeated pushes. This
reasoning does not extend to whole-string predicates. The constraints cannot express order, normalization or a count of
user-perceived characters.
