# ADR 0022: Function groups and opt-outs

- Status: Accepted

## Context

A caller may want a different `count_ones` while retaining the rest of a number's bit operations. An inherent method can
be omitted individually, but a shared trait supplies all its methods together. Even where omission is possible, removing
a name can change what another method calls.

## Decision

### What can vary independently

If `count_ones` were individually removable only when inherent, moving a declaration between expansion modes could make
its configuration impossible to express. Splitting every trait into one-method traits would instead expose that
implementation choice to all generic callers. Neither outcome helps a caller who wants a coherent set of bit operations.

The unit of selection is a trait or a group of related operations, independent of whether its methods are inherent or
shared. For methods, `with` and `without` select groups by purpose, not by compiler version. A trait and its named
conveniences belong together: `into` covers both destination-side `From` and the corresponding `into_*` methods. Related
constants and checked counterparts belong to their operation group. Compiler compatibility cuts across these groups (ADR
0010).

The boundary also matters inside generated code. In one text expansion, removing the inherent `as_str` did not simply
leave `Deref` with a missing method. Rust resolved the call through dereferencing to the unstable `str::as_str`. With
that feature available, the attempt to dereference a wrapper would call itself. Successful method resolution is not
evidence that an optional method is safe to depend on.

Optional groups are independent of the contracts that make the wrapper usable by other types. Construction, observation,
representation and required copying are not individual opt-outs. Neither is a protocol obligation implied by a friend
grant. An operation cannot depend on a separately removable method for access to the value.

### What an explicit choice means

A default describes a useful combination when its requirements are met. An explicit request describes something the
author intends to use. Treating them alike would either make disabling equality unexpectedly difficult or silently leave
a requested comparison out of the API.

Defaults yield to missing prerequisites; explicit choices do not. Removing `PartialEq` also removes a default
`PartialOrd`, but an explicit request for `PartialOrd` in that combination is contradictory. Removing a known group that
is already absent changes nothing. Where a supported derive and a generated implementation compete, only one can own the
trait.

## Rejected alternatives

- **Per-function opt-outs.** A shared trait cannot omit one method. Inline-only choices would need different dependency
  rules for checked methods, conversions and constructors.
- **Dependency checking by rustc alone.** Without an inherent `as_str`, a `Deref` implementation calling that name can
  resolve it through dereferencing itself. The result can be recursion rather than a compilation error.
- **Separate automatic and manual macros.** Both would need the same rules for generics, layout and validation, yet
  neither choice identifies which behavior the caller wants to replace.
- **Independent protocol and representation switches.** Removing a required friend trait breaks its consumers. A second
  representation or optional numeric `Copy` would invalidate assumptions of other wrappers (ADR 0019).

## Consequences

Replacing `count_ones` costs the entire `core_bits` group. The caller supplies any remaining methods they need. In
exchange, the same selection works across expansion modes, and changes to private helper names do not affect it.
