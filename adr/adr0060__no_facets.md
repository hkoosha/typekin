# ADR 0060: Facets removed

- Status: Accepted
- Date: 2026-12-09
- Related: `typekin-macros/src/integral/cfg.rs` (`Level`, `settle_slots`), `typekin-macros/src/integral/profile.rs`
  (`RhsKind`, `Slot`, `Slots`), `typekin-macros/src/integral/friend.rs` (`rhs_types`, `emitted_trait`),
  `typekin-macros/examples/my_tcp.rs`, `typekin-macros/examples/my_sequence.rs`; supersedes ADR 0010; ADR 0033, ADR
  0037, ADR 0059

## Context

Facets (ADR 0010) let one declaration give each right-hand type of an operator its own arithmetic, output (`produce`),
and assignments: `point - point -> offset` from the root, `point ± offset -> point` from a facet. They were the only way
to mix right-hand types with different outputs, because the generated `{Op}` impl was one blanket impl over the hidden
`{Op}Rhs` trait, and a caller's own `impl Sub<Offset<D>> for Point<D>` beside it failed with E0119 on every generic
wrapper. ADR 0059 replaced that blanket with one concrete impl per right-hand type, and a caller's own operator impl now
compiles beside the generated ones (`test_integral_generic::caller_operators`).

What facets still offered over a hand-written impl was convenience: a generated `checked_op(rhs)` for that type,
`+=`/`-=`, `const` operators, `panic_at` `Result` forms, and closure proofs. In exchange they were a second
configuration layer: the `facet` key and `Site::Facet` with its rejections, `FacetCfg`, slot claims and their overlap
error, the default facet, `Slots::by_facets`, the `FACET` capability policy, and a per-profile "can be a facet" column.

Their natural next use, dimensional products (`Current * Voltage = Power`), showed they compute the wrong thing. A facet
slot converts the friend into the left-hand primitive and combines the raw values with the left-hand profile's
arithmetic, then hands the raw result to `produce`. With `Current(u16)` and `Voltage(u16)` in mA and mV, `300 * 300`
panicked in debug (`attempt to multiply with overflow`) and gave `24464` in release (`90000 mod 65536`); `produce`
receives the overflowed `u16` and cannot widen it. The same declaration also lost the root's `Current * u16`. A
hand-written
`impl Mul<Voltage> for Current { type Output = Power; … Power::make(self.raw() as u32 * rhs.raw() as u32) }` gave
`90000` in both builds and kept `Current * u16`. Measured with rustc 1.102.0-nightly against the code at this ADR's
date.

## Decision

- The `facet` key is removed: it is an unknown attribute like any other. `FacetCfg`, `RhsKind::Facet`,
  `Slots::by_facets`, `Site::Facet` and its rejections, the `FACET` capability policy, `FACET_OPERATORS`,
  `FACET_OPERANDS`, `FACET_ASSIGNMENTS`, the profile table's facet column, and the facet-only helpers they used are
  gone.
- One root configuration builds every operator's slots (`settle_slots`). Its `produce` and its profile's arithmetic
  apply to every right-hand side: the wrapper, its own primitive, and every friend holding the slot's capability.
- A right-hand type with an output or arithmetic of its own is the caller's hand-written impl. It builds through
  `make`/`try_make`, so validation and the invariant are the same as for a generated operator; under `hide_in` the value
  field is private, so it cannot build otherwise.
- `examples/my_tcp.rs` and `examples/my_sequence.rs` generate `point - point` and write `point ± offset` by hand.

## Consequences

- A hand-written right-hand type gets no generated `checked_op`, `OpAssign`, `const` impl, `panic_at` `Result` form, or
  closure proof; the caller writes what they need. `checked_op<R: {Op}Rhs>` cannot take it, since `{Op}Rhs` is private.
- Dimensional arithmetic (`Current * Voltage = Power`) has no declarative form. Hand-written impls widen and scale
  correctly; a declarative design is a separate feature (output-typed relations computing in the output's primitive),
  not facets.
- Every description of facets in earlier ADRs (0010, 0011, 0016, 0018, 0028, 0033, 0036, 0037, 0040, 0041, 0047, 0049,
  0050, 0055, 0059, and others) describes removed behavior. `README.md` still documents facets until it is updated.
- The checked-in expansions of `my_tcp` and `my_sequence` are stale until regenerated.

## Rejected alternatives

- **Keep facets.** After ADR 0059 their only remaining value is convenience for mixed right-hand types, which is rare on
  validated types, and their one compelling new case (dimensional products) they compute wrongly.
- **A per-friend `produce` (`friend = f(Offset) -> Math produce Self`).** A single-friend facet under another name: the
  same configuration layer, and the same left-hand-primitive computation.
