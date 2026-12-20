# ADR 0007: Failure messages and error types

- Status: Accepted

## Context

A panic should identify the wrapper and the violated rule. A caller handling a rejection may also need the rejected
value or a validator's explanation. Collecting this information on every failure introduces costs even when the caller
discards the error and can make construction depend on allocation, runtime formatting or `std`.

## Decision

### Static messages and failure context

Give each typekin failure a static explanation derived from the declaration: the type, what failed, and the relevant
rule as written. Append context after `: `, never inside the explanation. For example, a constructor can report
`RetryLimit: value not in 1..=10`; displaying its error for a particular input adds `: 50`.

Runtime panics use the static explanation alone. The call site identifies the operation. Leave failures owned by Rust to
Rust (ADR 0009). For returned errors, `message()` gives the static part and `Display` appends available context, first
the value and then any reason. Serde rejections use the same convention. Compile-time diagnostics can append a literal's
spelling or a proof's counterexample without introducing runtime formatting.

Allow a declaration to supply a domain-specific name (`noun`) or replace the entire ingress explanation (`message`). The
latter does not rewrite unrelated failures. Both are literal wording, not format strings. Avoid quotation marks and
backticks in generated wording; quote members of a text set where their boundaries would otherwise be ambiguous.

### Error types and payloads

The default error carries the rejected raw number, distinguishes a rejected result from an arithmetic failure (ADR
0008), or uses `()` for a failure without a payload. Rejected values retain their raw type.

`error = Name` requests a concrete error local to the declaration, implementing `core::error::Error`. Represent only
failures relevant to that type. A numeric error can distinguish `Invalid(raw)` from `Arithmetic`; a numeric parse
failure has its own zero-sized error. Naming these failures must not enlarge the corresponding results. Fallible
conversions to other primitives keep their own minimal errors.

**Text rejection reasons (G4).** Text errors can identify a failed constraint and its location (ADR 0032). A validator
can supply a typed reason, or a parser its own error (ADR 0033). Preserve the first rejection, not the rejected text
buffer. Reason-bearing callbacks declare a common reason type that need only implement `Display`. Choosing structured
detail can cost space; a caller-supplied payload in particular has no typekin-imposed size bound. Without a named error
the caller still receives `()`, even when a deserializer can present the reason.

## Rejected alternatives

- **Format every panic with the value, operator and failing subexpression.** This retains formatting code on ordinary
  paths and can require additional checks to distinguish causes. Returned errors provide context on demand.
- **Interleave data with the explanation or allow placeholders.** A consumer could no longer recognize the same failure
  by its static prefix across constructors, logs and deserialization.
- **Store messages, locations or backtraces in each error.** Even a discarded error can incur capture costs. Static
  messages can be derived from the type. The caller can capture application context when handling the error.
- **One error for every API, supplied by the caller or shared crate-wide.** Combining unrelated payloads can increase
  the size of small results and introduce generic conversion requirements into constant construction. Applications can
  combine errors at their own boundaries.
- **Box or stringify callback failures, or infer a distinct reason type per callback.** Boxing and stringifying lose the
  allocation guarantee. A macro cannot infer an arbitrary function's return type from its path.

## Consequences

Callers can match a typed failure without parsing prose and format it only when needed. A bare panic deliberately
provides less context. Logging or escaping the actual input remains the consumer's responsibility.
