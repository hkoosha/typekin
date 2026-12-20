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

Each failure has a static explanation independent of the failing value. By default it identifies the wrapper, subject
and rule as declared: `RetryLimit: value not in 1..=10`. A declaration can change the wording without introducing a
format string. A typekin runtime panic carries only that explanation. When context is available, it follows the same
prefix, as in `RetryLimit: value not in 1..=10: 50`. This lets an error's `Display`, a Serde rejection or a compile-time
diagnostic add detail without changing the identity of the failure.

A panic already points to the caller. Even formatting an unchanging string through `Display` can leave a formatting
argument at every panic site. A literal needs no such machinery and can be used during constant evaluation. A
deserializer, by contrast, is already producing a report and has the offending value in hand. Appending it there makes
the input identifiable without imposing formatting on an ordinary validation failure.

### What travels with a returned error

A caller trying a fallback may discard the error immediately. A caller propagating it with `?` into a general error type
needs more than a bare number, but not a copy of the message with each number. These two uses account for the difference
between the default and named forms.

Returned errors carry data rather than the explanation. By default that means the rejected raw number, an optional
number when arithmetic itself can fail (ADR 0008), or `()` when there is no payload. `error = Name` gives the
declaration its own concrete `core::error::Error` with a static `message()`. Naming a numeric failure preserves the size
of its result; a failure without data needs no storage.

The distinction between retaining data and collecting a report is measurable. In the original integer probe, adding a
backtrace turned an eight-byte result into a 56-byte result returned through memory. Even a caller that immediately took
`.ok()` paid for capture: a call with side effects cannot be discarded with its return value.

**Text rejection reasons (G4).** Retaining an input buffer can cost more than explaining its rejection. A named text
error instead identifies the first failed constraint and its location where applicable, or carries a parser's error or a
callback's reason. Reason-bearing callbacks declare one common type requiring only `Display`. This keeps the reason
available as data without boxing it or imposing unrelated traits. Such a payload can enlarge the result. Without a named
error the caller gets `()` even when a deserializer can present the reason.

## Rejected alternatives

- **A formatted panic with the value, operator and failing subexpression.** It retains formatting code and can require
  additional checks just to distinguish causes.
- **Placeholders or data interleaved with the explanation.** The same failure would lack a common static prefix across
  constructors, logs and deserialization.
- **Messages, call sites or backtraces stored in each error.** Capture and storage costs apply even to a discarded
  error. The application knows which context matters.
- **One caller-supplied or crate-wide error.** Unrelated payloads can enlarge small results, and generic conversions
  introduce bounds into constant construction.
- **Boxed or stringified callback failures, or inferred per-callback reason types.** The first two can allocate. A macro
  cannot infer a function's return type from its path.

## Consequences

Callers can match failures without parsing prose and format them on demand. A panic alone cannot recover the rejected
input. The application controls how much of that input to log and how to escape it.
