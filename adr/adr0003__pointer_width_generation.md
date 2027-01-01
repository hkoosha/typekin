# ADR 0003: Pointer-width code generation

- Status: Accepted

## Context

A procedural macro runs on the build host. On a 64-bit host every `u32` fits in `isize`. On a 32-bit target the same
cast turns `u32::MAX` into `-1`. A conversion advertised as lossless on the strength of the host's range would change
the value in the consuming program.

## Decision

A pointer-sized integer in a declaration describes the target, even while the declaration is being processed on the
host. This affects both the code that runs and the code that exists. In a 64-bit-host to wasm32 build, using the host's
range made a fallible conversion of `2^32` to `usize` return `Ok(0)`. The same assumption made a fifth byte accessor
available on a four-byte value. A range check at the cast would fix only the first problem.

One expansion consequently describes the alternatives for 16-, 32- and 64-bit pointers. The consumer's target selects
among them. This puts the choice where Rust knows the width, while leaving the macro able to reason about concrete
bounds. For example, `..=70_000` on `usize` covers the whole 16-bit range but only part of the wider ranges. The bound
is a mathematical constraint, not a value to truncate before interpreting the set.

### When a difference between targets is acceptable

The distinction is between a fact the declaration relies on and a capability a target can offer. An operation without a
check relies on closure at every width (ADR 0005). If closure failed at one width, an invalid result could escape
validation there. Likewise, an unconditional nonzero representation needs exclusion of zero at every supported width.

A conversion, by contrast, can be available only where it is lossless. Every `u32` fits in a 64-bit `isize`, but the
upper half of the same range does not fit on a 32-bit target. Restricting that conversion to 64 bits preserves useful
operations without making the declaration itself nonportable.

## Rejected alternatives

- **Host constants or the macro's own `cfg`.** Both describe the machine running the macro.
- **Cargo's build-script environment.** Its target information is not a guaranteed input to procedural macros.
- **Symbolic bounds throughout expansion.** Without concrete limits, equivalent ranges can retain redundant tests.
- **Handwritten conversion tables.** They duplicate range information and can miss distinctions such as the negative
  half of `i16` that does not fit in `u16`.

## Consequences

Width-dependent declarations can cost more to expand even though only one variant is compiled for a target. Portable
code can rely on the unconditional guarantees but not on the same conversions or high byte accessors being available
everywhere.
