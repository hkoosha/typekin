# ADR 0010: Constness levels express compiler compatibility

- Status: Accepted

## Context

A Rust release can make an integer operation and a text operation usable in constants while leaving closely related
operations unavailable. What stabilizes together says nothing about which methods a library wants to guarantee as
`const`. It does matter to a crate that has to compile on a particular version of Rust.

There is also a cost to making more operations constant. A generated function that calls a validator in a constant
context requires a const-callable validator. Inferring the level from the compiler running the build could turn a
working declaration into a compilation error on a newer toolchain.

## Decision

### What a level selects

A constant constructor is useful only if everything on its path can run in a constant. For a validated counter that path
includes user code. The same validator may be reached through a step as well as through construction. Making just one
constructor non-constant does not relieve the validator of its obligations if a constant step still calls it.
Conversely, a read of an existing counter can be constant without invoking the validator at all.

This makes a set of independently configurable switches a poor description of compatibility. A caller would need to know
the internal call graph to predict which combinations compile. The macro cannot infer the answer by inspecting a
callback either: it sees a path, not the definition Rust will resolve. Silently dropping constness on that basis would
move an error from the declaration to some other crate's constant expression.

`konst` selects a compiler baseline for the whole declaration, including embedded types. It is a compatibility choice,
not a way to design a public API one group of methods at a time. A downstream caller can rely on a particular constant
call, but the milestone does not say which calls the declaring library intends to guarantee.

### Why the levels name releases

A stable milestone names the Rust release that supports it, for example `stable_1_97` for Rust 1.97. The milestones
increase strictly: each includes all earlier capabilities and adds at least one. A release that adds none has no
milestone. A particular declaration can be identical at two levels.

The distinction between omission and an explicit choice lets a crate adopt a newer compiler's capabilities without
requiring every other crate using typekin to do so. It also avoids inventing a permanent name for a coincidental group
of operations stabilized together.

Omission selects the highest milestone supported by typekin's minimum Rust version. An explicit milestone stays fixed
when that minimum rises. It neither lowers typekin's minimum nor changes with Cargo feature resolution. Bare `stable`
means complete stable support for every eligible operation, never a moving subset. Once typekin's minimum supports that
level, `stable` is the default and the versioned names are deprecated, with removal at the 2.0 boundary.

### What the level does not select

A named flag is already offered as a constant. Deferring its validation to run time would leave callers able to obtain
an invalid value simply by naming it. Likewise, a proof used to justify unchecked construction cannot become a run-time
promise merely because the caller wants no constant methods.

`none` opts out of configurable constness. It does not waive compile-time obligations such as proofs or validation of
named flags. `nightly` permits unstable constant evaluation while that adds capabilities beyond stable Rust. The
separate `with = nightly` flag permits unstable facilities unrelated to constness. Neither choice implies the other.

For instance, permission to implement Rust's unstable `Step` trait says nothing about whether a user's validator can run
in a constant. Conversely, a crate can want const trait calls without wanting new unstable operations in the wrapper's
API.

## Rejected alternatives

- **One switch per operation or group.** Per-feature `konst_*` flags turn compiler compatibility into a second method
  selection system. Retaining old milestones to avoid particular callbacks would recreate that system with arbitrary
  groupings determined by Rust's release schedule.
- **A `read` level.** A read need not be free of validation. Extracting a packed field, for example, can run its type's
  validator (ADR 0029). Exempting user code would define a different axis from compiler compatibility.
- **Calendar dates.** A date does not directly identify the Rust version a crate can put in its manifest.
- **A moving `progressive` or partial `stable` level.** The same spelling could impose different compiler or callback
  requirements on different builds. The default already tracks typekin's declared minimum.
- **One switch for all unstable facilities.** A type may need a nightly-only operation without needing constant trait
  calls, or the reverse.

## Consequences

A crate can use a newer compiler's facilities without raising the minimum for other users of typekin. The declaring
crate supplies the required feature gates and callbacks. Rust rejects an invalid constant call; typekin does not
silently weaken the declaration. Choosing `none` to accommodate a runtime callback also gives up configurable constant
reads. Sharing implementations does not reduce the constant calls available at the selected level (ADR 0041).
