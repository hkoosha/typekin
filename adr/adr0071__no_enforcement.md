# ADR 0071: No `enforcement`

- Status: Accepted; `panic_at = nothing`, named here, is now the `checked` profile (ADR 0072)
- Date: 2026-12-10
- Related: `typekin-macros/src/integral/cfg.rs` (`WrapperWide`), `typekin-macros/src/integral/maker.rs`,
  `typekin-macros/src/integral/compute.rs`, `typekin-macros/src/integral/within.rs`,
  `typekin-macros/src/domain/within.rs`, `typekin-macros/src/text/maker.rs`, the runtime render (`TextEdit`); supersedes
  ADR 0036, removes `WITHIN_LAX` of ADR 0058, amends ADR 0021, ADR 0039, and ADR 0051

## Context

ADR 0036 added `enforcement = lax | invariant | strict` to say who checks a failure that panics. `invariant`, the
default, runs typekin's validation in every build and leaves rustc's own checks to rustc: overflow per Cargo's
`overflow-checks`, `/ 0` and `MIN / -1` in every build. `lax` ran typekin's panicking checks only with debug assertions,
so a release build could hold a value outside its domain; a `lax` type then published no domain (`WITHIN_LAX`), got no
enum storage and no `unsafe`, and was an error at `panic_at = nothing`. `strict` prechecked every failure rustc would
catch, in every build, with typekin's messages. With `panic_at` the key formed a 3 × 2 grid of behaviors.

The owner's review: drop the key; the default must stay as fast as plain Rust, and stricter overflow handling must stay
possible.

## Decision

- `enforcement` is no key: `enforcement = …` is an unknown attribute in every family. Every type behaves as `invariant`
  did.
- `lax` goes with everything it gated: the debug-only checks, `WITHIN_LAX` and the "has enforcement = lax" proof errors,
  the `unsafe_code = deny` default under it, and its exclusions from enum storage, proofs, and the runtime.
- `strict` goes with its prechecks and messages, text's index prechecks, and the runtime's `TextEdit::STRICT`.

## Consequences

- Default output and cost are unchanged.
- Stricter overflow handling stays available: `overflow-checks = true` in the release profile (crate- or package-wide;
  generated code compiles in the user's crate and follows it), `panic_at = nothing` (checked arithmetic in every build,
  failures as `Err`), and `sequential` (checked `+` and `-`). What is gone is a per-type panic on overflow in release
  for every operator with typekin's message; division by zero, `MIN / -1`, and text index errors panic as before, with
  rustc's or `String`'s message.
- Every integer type can now be a `Within`, `typekin`, and `Rescale` source; none publishes `WITHIN_LAX`.
- The unsafe form U4 (`assert_unchecked` of a checked division's divisor) is retired: without `strict`, no configuration
  divides under checked arithmetic (`sequential` and `counter` have no `/`). The runtime loses `TextEdit::STRICT` and
  `Messages::text_index`; text types no longer publish `TEXT_LAX`.

## Rejected alternatives

- **Keep `strict` alone.** Its only effect beyond rustc's checks is release-build overflow per type, which the options
  above cover; the precheck machinery and its messages stay only for that.
