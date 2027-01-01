# ADR 0007: Failure messages and error types

- Status: Accepted

## Context

A constructor rejecting `50` for a retry limit of `1..=10` can explain the rule without formatting the input. A caller
handling that rejection may need the number itself. A text validator may instead know why a string failed. Capturing a
formatted report in every case would charge even callers that discard the error and could require allocation in code
otherwise usable with `core` alone.

## Decision

### What belongs to the rule

The same bad retry limit can occur in a constant, in a configuration file or in an expression whose author assumed the
limit was valid. The rule being broken is identical. The audience and the cost of explaining it are not.

Each failure has a static explanation independent of the failing value. By default it identifies the type, subject and
rule as declared: `RetryLimit: value not in 1..=10`. A declaration can change the wording without introducing a format
string. A typekin runtime panic carries only that explanation. When context is available, it follows the same prefix, as
in `RetryLimit: value not in 1..=10: 50`. This lets an error's `Display`, a Serde rejection or a compile-time diagnostic
add detail without changing the identity of the failure.

A panic already points to the caller. Even formatting an unchanging string through `Display` can leave a formatting
argument at every panic site. A literal needs no such machinery and can be used during constant evaluation. A
deserializer, by contrast, is already producing a report and has the offending value in hand. Appending it there makes
the input identifiable without imposing formatting on an ordinary validation failure.

### What travels with a returned error

A caller trying a fallback may discard the error immediately. A caller propagating it with `?` into a general error type
needs more than a bare number, but not a copy of the message with each number. These two uses account for the difference
between the default and a generated error type.

Returned errors carry data rather than the explanation. By default that means the rejected raw number, an optional
number when arithmetic itself can fail (ADR 0008) or a friend's value may not fit the primitive (ADR 0024), or `()` when
there is no payload. The overlay `error` gives the declaration its own concrete `core::error::Error` with a static
`message()`. Such a type for a numeric failure preserves the size of its result; a failure without data needs no
storage.

Whether to have an error type is a yes-or-no question, so it is an overlay (ADR 0014). Its name is not a question at
all: the error of `Level` is `LevelError`. Whoever reads a signature then knows which type failed, and whoever writes
one needs no lookup. An author who needs another name can write `type BadLevel = LevelError;`. The parsing error,
`LevelParseError`, already worked like this.

The wording is separate, in `error_msg`. It is not part of the error value, which holds the rejected number. It also
applies where there is no error type, since a panic and a deserializer explain a rejection too.

The flags of a bitflag and their value type are two types, but only the value type rejects anything. So the overlay is
written once, on the enum beside `error_msg`, and the error carries the name of the value type.

The distinction between retaining data and collecting a report is measurable. In the original integer probe, adding a
backtrace turned an eight-byte result into a 56-byte result returned through memory. Even a caller that immediately took
`.ok()` paid for capture: a call with side effects cannot be discarded with its return value.

### Which check failed

`domain = 100..=999 & self::has_prefix(_) & self::is_assigned(_)` can fail in three ways. A message listing all three
leaves the reader to find out. The author's functions answer only yes or no, so the name of the one that rejects is the
explanation, and a rule that needs a finer one is written as several functions.

A branch per function would record the name at the failure, but it also keeps the compiler from joining the checks into
one condition. For three small checks on a `u32`, that took 20 instructions with two jumps instead of 13 without any,
and a loop over many values was no longer vectorized. A numeric error already holds the rejected number. Its `Display`
and `rejected_by()` therefore run the checks again, one by one, when somebody asks. Validation pays nothing and no
result grows. A function may answer differently the second time; then the whole rule is reported, as `message()` and
panics always do. Several functions that need not be `const fn` cannot be told apart this way: if the first one accepts
the value now, the next one would get the blame. Such an error names only the set or the whole rule and has no
`rejected_by()`.

**Text (G4).** Retaining an input buffer can cost more than explaining its rejection, so a text error cannot ask again.
It records the failure instead: a generated error identifies the first failed constraint and its location where
applicable, the function by a variant of its name, or carries a parser's error, which can enlarge the result. Checks of
text are mostly loops, which seldom join. Without one the caller gets `()` even when a deserializer can name the check.

## Rejected alternatives

- **A formatted panic with the value, operator and failing subexpression.** It retains formatting code and can require
  additional checks just to distinguish causes.
- **Placeholders or data interleaved with the explanation.** The same failure would lack a common static prefix across
  constructors, logs and deserialization.
- **Messages, call sites or backtraces stored in each error.** Capture and storage costs apply even to a discarded
  error. The application knows which context matters.
- **A free name for the error type, `error = TooHigh`.** The name has to be looked up, and it can clash with the other
  names beside the type, which needs rules and diagnostics of its own. An alias does the same (ADR 0997).
- **The wording as a part of the error, `error = LevelError("words")`.** It looks like a value that holds the text, and
  it leaves a type without an error type no natural place for its wording.
- **One caller-supplied or crate-wide error.** Unrelated payloads can enlarge small results, and generic conversions
  introduce bounds into constant construction.
- **Reasons returned by the author's functions**, `check(_) -> Reason`. The macro cannot see what a function returns, so
  the type has to be written beside it, one for the whole declaration; boxed or stringified reasons can allocate. A
  number has no less need of a reason than a text, so offering it to text alone has no justification, and offering it to
  both would put a branch and a payload into every validation.

## Consequences

Callers can match failures without parsing prose and format them on demand. A panic alone cannot recover the rejected
input. The application controls how much of that input to log and how to escape it.
