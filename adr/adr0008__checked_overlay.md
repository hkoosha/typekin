# ADR 0008: Report failures with the `checked` overlay

- Status: Accepted

## Context

A caller can choose a fallible method for one operation (ADR 0021). That does not prevent another expression on the same
type from panicking, and an absent result does not explain whether arithmetic failed or validation rejected a value.
Some types need reporting to be a property of their whole generated numeric API.

## Decision

Make `checked` a modifier of the other overlays (ADR 0014). It determines how failures are handled, not what kind of
number the type represents. Its position in the overlay list does not matter. Wrapping arithmetic still wraps and
saturating arithmetic still saturates.

Under `checked`, generated operations report failures rather than panic. Detect arithmetic failures in every build,
independent of Rust's overflow settings. A reporting operator returns a `Result` that distinguishes two cases:

- `Err(None)` means there is no raw result, as with integer division by zero or ordinary integer overflow.
- `Err(Some(raw))` means arithmetic produced a result the target cannot accept.

For example, adding 90 to 90 on a checked `u8` wrapper limited to `1..=100` rejects 180. Multiplying the same operands
has no representable `u8` result to reject. A named error preserves the distinction (ADR 0007). A fold reports the first
failing step rather than validating only its final value.

Do not change the signature of a named function to make it report. Omit a form that would have to panic and retain its
reporting counterpart. Assignment, for example, has no place to return an error. Reject explicit requests that conflict
with the guarantee. Keep infallible construction from a proven `Within` source: the proof discharges the obligation
rather than hiding a possible failure (ADR 0026).

Validate ordinary operation results instead of relying on optional closure proofs to remove checks (ADR 0005).
Saturation into the domain is valid by construction; only a genuinely fallible operation such as division by a possible
zero needs a reporting result there (ADR 0016).

## Rejected alternatives

- **A separate panic setting, a flag, or a checked twin of each entry point.** These duplicate the mechanism that
  already composes the availability and behavior of operations.
- **Intermediate panic levels.** Reporting invalid values but panicking on division by zero breaks the guarantee.
  Leaving overflow to the build can even report success for a wrapped value in the domain (ADR 0009).
- **Only `Option` or individual fallible methods.** The former erases the reason for failure. The latter leave operator
  syntax outside the reporting contract.
- **Change every function to return `Result`, or remove every infallible form.** Both force callers to handle impossible
  errors, including conversions that carry a compile-time proof.

## Consequences

Callers can propagate operator failures with `?` and distinguish bad arithmetic from a domain violation. They give up
forms that cannot express failure. The guarantee covers typekin's generated operations, not panics inside arbitrary
caller code, and does not turn a failed compile-time obligation into a runtime error.
