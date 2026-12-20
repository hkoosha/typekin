# ADR 0008: Report failures with the `checked` overlay

- Status: Accepted

## Context

Selecting a fallible method for one operation (ADR 0021) leaves the behavior of other expressions unchanged. An `Option`
result also does not distinguish arithmetic failure from validation failure. Some applications require the entire
generated numeric API to report both cases without panicking.

## Decision

Make `checked` a modifier of the other overlays (ADR 0014). It selects failure reporting independently of arithmetic and
of its position in the overlay list. Wrapping and saturating operations retain their respective overflow semantics.

Under `checked`, generated operations report failures rather than panic. Detect arithmetic failures in every build,
independent of Rust's overflow settings. A reporting operator returns a `Result` that distinguishes two cases:

- `Err(None)` means there is no raw result, as with integer division by zero or ordinary integer overflow.
- `Err(Some(raw))` means arithmetic produced a result the target cannot accept.

For example, adding 90 to 90 on a checked `u8` wrapper limited to `1..=100` rejects 180. Multiplying the same operands
has no representable `u8` result to reject. A named error preserves the distinction (ADR 0007). A fold reports the first
failing step rather than validating only its final value.

Preserve the signatures of named functions. Omit forms that would have to panic and retain their reporting counterparts.
Assignment, for example, cannot return an error. Reject explicit requests that conflict with the guarantee. Construction
from a proven `Within` source remains infallible because the proof excludes rejection (ADR 0026).

Validate ordinary operation results without applying optional closure proofs (ADR 0005). Saturation into the domain
produces valid results by construction. Division still requires a reporting result if the divisor can be zero (ADR
0016).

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
