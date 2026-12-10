# ADR 0070: Hiding without a key

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/zmachinery/zz_hide.rs` (`HideIn`, `Envelope`), `typekin-macros/src/zmachinery/zz_lib.rs`
  (`Key`, `REJECTIONS`), the configuration parsers of integral, text, bitflag, packed, duration, and bytes; amends ADR
  0005

## Context

ADR 0005 moved each annotated item and its generated code into a private module, re-exported where it was declared, with
`hide_in = name` to name the module and `hide_in = none` to turn hiding off. Nobody needs to name the module, and `none`
reopens the hole hiding closes: with the private value field reachable from the defining module, that module can store a
value outside the domain. The generated code trusts the domain (proven results through `_proven`, `Within` sources
through `_within`, enum, niche, pattern, and `NonZero` storage, and under the default `unsafe_code = allow` the
`assert_unchecked` of the hull), so such a value is undefined behavior, not just a wrong value.

## Decision

- `hide_in` is no key: `hide_in = …` is an unknown attribute in every family. Every family hides, in `__` plus the
  snake-cased type name.
- The machinery stays: `HideIn::Default` and `HideIn::Off` remain, `Off` constructed only by typekin's own tests to read
  the unhidden expansion, with a comment on why no configuration selects it. `HideIn`'s parser, `HideIn::Named`, and the
  nested-integral rejection of the key are gone.

## Consequences

- A declaration inside a function body cannot see items declared in that function from the module; they move to module
  level (formerly also `hide_in = none`).
- A user item named like the hidden module collides; rename it.
- Tests that used `hide_in = none` for field access or token inspection set `HideIn::Off` on the parsed configuration
  (unit) or use the generated API (e2e).

## Rejected alternatives

- **Keep `hide_in = none` behind `unsafe_code = allow`.** The unsoundness does not need `unsafe` in the user's code;
  safe code in the defining module suffices.
