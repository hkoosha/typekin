# ADR 0003: Pointer-width code generation

- Status: Accepted

## Context

A procedural macro runs on the build host. A 64-bit host can represent `2^32` as a `usize`; a 32-bit target cannot.
Using the host's bounds to select a lossless cast can silently turn that value into zero on the target.

## Decision

Analyze `usize` and `isize` for 16-, 32- and 64-bit targets in one expansion. Select width-dependent code with
`cfg(target_pointer_width)` in the consuming crate. Share analysis and generated code where the widths agree.
Fixed-width values need no separate analysis unless the operation also involves a pointer-sized type.

Interpret domain bounds mathematically at each width. For example, `..=70_000` on `usize` covers the entire 16-bit range
but constrains wider targets. Fold the bound on the narrow target rather than emitting a literal that cannot fit or
truncating it. Evaluate primitive limits such as `isize::MAX` at the target width.

An unconditional guarantee needs a proof at every supported width. This includes closure, zero exclusion and refinement.
Where the API itself depends on representability, expose the applicable operation on each target. For instance, all
`u32` values fit in `isize` only on a 64-bit target. Derive losslessness from range inclusion, using the source's public
bounds where justified (ADR 0018).

## Rejected alternatives

- Host constants and `cfg` in the macro describe the build host, which can differ from the target. Cargo supplies target
  information to build scripts through an environment that procedural macros cannot rely on.
- Leaving bounds symbolic avoids host dependence but misses range merges that eliminate runtime comparisons.
- Handwritten conversion tables duplicate the bounds and can overlook signedness: `-1i16` does not fit in `u16`.

## Consequences

Expansions can contain several variants, but the target compiles only its own. Portable callers cannot assume that an
infallible conversion or a high byte accessor available on one target exists on another.
