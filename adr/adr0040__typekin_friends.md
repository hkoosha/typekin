# ADR 0040: Friends with a typekin domain, replacing blind trust

- Status: Implemented (`master@23254e2:PLAN_1.md` Phase 4b; text friends Phase
  10)
- Date: 2026-11-28
- Related: `master@23254e2:PLAN_1.md` §3.7, §5 (L17-L20, L38), §7 (Q30-Q33);
  `src/zz_friend.rs` (`Capability`, per-site tables, `check_within`, protocol
  emission), `src/friendship.rs`, `src/integral_friend.rs` (friend `Make`),
  `src/integral_items.rs` (`_blind_trust`), `src/text.rs` (`_blind_trust`),
  `src/zz_hide.rs` (`blind_trust_visibility`), `src/integral_within.rs`
  (`make_within_source`), `src/zz_domain_within.rs` (`Opaque`), `src/zz_lib.rs`
  (`Validation`), `examples/my_blind_trust.rs`; ADR 0005, ADR 0008, ADR 0009,
  ADR 0014, ADR 0021, ADR 0024, ADR 0028, ADR 0036, ADR 0039

## Context

Blind trust lets a value enter a wrapper unvalidated: the `unsafe` friend
capability (`Capability::Unsafe`, an `unsafe trait` protocol), and
`with_blind_trust` with its `_blind_trust` constructors, in integral, text and
bitflag. Its real use is a friend whose domain typekin already knows, where
validation repeats work. `Within` (ADR 0024) covers a friend whose domain is
wholly inside the target's, and nothing covers partial overlap.

## Decision

- **Blind trust goes (L17)** in every family: `Capability::Unsafe` and its
  `implies` row, the `unsafe trait`/`unsafe impl` protocol emission and
  standalone `friends`' share of it, `with_blind_trust`
  (`IntegralFlag::WithBlindTrust`, `TextFlag::WithBlindTrust`), the
  `_blind_trust` constructors with `blind_trust_visibility` and
  `IntegralName::BlindTrust`, the `Within`-beside-`unsafe` diagnostic
  (`check_within`), `settle_panic_at`'s rejection of both, and
  `examples/my_blind_trust.rs` with its fixtures and tests.

- **Replacement (L18): a marker on the friend declaration** (Q32, answered
  2026-11-28), outside the capability list:
  `friend = typekin _(Percent) -> Math`. It says the friend is a typekin type
  with a generated domain.
  - It is a property of the friend, not a capability: it applies to whatever the
    friend can do, construction (`Make`) and, where useful, the right-hand side
    of `Math` and `Bit`.
  - Primitive friends reject it with a targeted diagnostic: their domain is the
    whole type.
  - A friend without the hidden `__TYPEKIN_WITHIN_V1_*` constants (not a typekin
    type, or `without = within_source`) fails to compile at the marker. A `lax`
    friend publishes none (L38) and fails too.
  - A friend whose published form is `Opaque` (callbacks, lenses, caps) gets
    full validation, apart from what its 8-bit table proves.

- **Domain-aware construction.** Construction from a marked friend is validated
  `Make` that skips every check the friend's domain guarantees and validates the
  rest. Nothing has to be contained; partial overlap is not an error. Below
  `panic_at = anything` construction through it is `try_of`, and `of` keeps
  taking `Within` friends only (ADR 0028).

- **Per check (Q31, answered 2026-11-28).** The target's validation splits into
  its top-level conjuncts (domain atoms, each callback; `Validation`). For each
  conjunct rustc computes a constant from the friend's published form, with the
  `Within` subset check, saying whether the friend's domain implies it; the
  conjunct is emitted as `IMPLIED || check(raw)`, which rustc folds. The 8-bit
  table gives exact answers for `u8`/`i8` friends. The subset check and the
  forms need formal evidence (ADR 0003, Q10).

- **`Within` (Q33, answered 2026-11-28)** is the marker plus the requirement
  that nothing is left to check; it fails to compile otherwise, as today.

- **The friend's domain is always trusted (L19).** Typekin never checks what
  that domain guarantees, even when user `unsafe` code built an invalid friend
  value. Two limits: the safe storage path still tests zero for `NonZero`
  storage (LLVM folds it where the friend's storage tells it the value is not
  zero, ADR 0038; U2 removes it under `unsafe_code = allow`, the default, ADR
  0039); and a `lax` friend is rejected (above).

- **Which capabilities imply `Make` (L20; Q30, answered 2026-11-28).** A
  capability implies `Make` only where it already reaches the friend's value
  through valid operations, so `Make` adds no power. `Math` and `Bit` imply it
  unconditionally; that `Make` validates the friend's value like any other, and
  a domain-aware friend skips only what its domain guarantees:

  | Capability                           | Before                      | Now          | Reason                                                                                                                                                                                   |
  |--------------------------------------|-----------------------------|--------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
  | root `Math` (integral)               | implies `Make` and `Bit`    | keep         | `0 + friend` or `1 * friend` already builds the friend's value; `Make` validates either way                                                                                              |
  | root `Math` (float)                  | implies `Make`              | keep         | as above                                                                                                                                                                                 |
  | root `Bit` (integral, bitflag value) | does not                    | imply `Make` | `0 \| friend`, `0 ^ friend` or `!0 & friend` builds it the same way; a bitflag value's domain always contains 0                                                                          |
  | `Rel`                                | does not                    | do not imply | comparing is not producing: a type that compares against the wrapper need not be one it is built from. ADR 0008: "Do not grant operations merely because a conversion exists"           |
  | `Within`                             | implies `Make`              | keep         | it only changes how `Make` constructs                                                                                                                                                    |
  | facet `Math`/`Bit`                   | do not                      | do not imply | `Make` is wrapper-wide while facets are per operator slot (ADR 0010). Facets serve pairs like a point and its offset, where building a point from an offset is the mistake they prevent |
  | bitflag root `Bit` (enum-left)       | does not                    | do not imply | the enum's values are its variants; building the enum from a friend has no meaning                                                                                                       |
  | text self-only `Rel`                 | n/a                         | no           | the friend is the type itself                                                                                                                                                            |
  | the typekin-domain marker            | n/a                         | no           | it is a property of the friend: it changes how `Make` works where a capability provides `Make`                                                                                           |

  The identity argument needs the identity (0, 1 or all ones) to be valid in the
  target's domain; `Math` has implied `Make` without that condition since ADR
  0008.

- **Text** lost blind trust in Phase 4b; `master@23254e2:PLAN_1.md` Phase 10
  added text friends with a typekin text domain,
  `friend = typekin _(Source) -> Make`, where every source literal must lie in
  the target's literal domain (ADR 0021 amendment 2026-11-29).

## Rejected alternatives

- **Keeping blind trust.** It accepts any value unvalidated; the marker keeps
  only the trust a published domain justifies.
- **The marker as a capability.** It changes how other capabilities construct;
  it grants nothing by itself.
- **Requiring containment.** That is `Within`; partial overlap still saves the
  implied checks.
- **Checking a trusted friend's domain anyway.** Repeats the work the marker
  exists to skip (L19).

## Implementation notes (2026-11-29)

- `Friend::typekin` holds the marker; `parse_typekin_marker` reads the word
  `typekin` before a declaration, not a conversion path that starts with it
  (`typekin::conv(Source)`). `CapabilityPolicy::typekin` rejects it per site:
  floats, facets, text, the bitflag root; standalone `friends` rejects it at
  parse. `check_typekin` rejects, at the marker or conversion, primitive
  friends, explicit conversions (the friend converts as `_` does, through its
  lossless `Into`, which exists only where every value fits), `Within` beside
  it, and a friend without `Make`; `check_typekin_targets` rejects the target
  itself.
- Per friend `n`, the target has `__TYPEKIN_IMPLIED_{n}: &[bool]` (per pointer
  width where the conjuncts differ): callbacks first, then the domain's
  top-level conjuncts (`ResolvedDomain::conjuncts`, each with its form from
  `conjunct_values`). An 8-bit source's table decides each const-callable check
  exactly; otherwise the source's form against each conjunct's form with the
  `Within` subset check (E11), callbacks staying checked. Sources publish
  `__TYPEKIN_WITHIN_V1_LAX`, and a `lax` source fails to compile in that
  constant. Non-generic targets force it during `cargo check`, as `Within`
  proofs are.
- `_typekin_{n}` is `_or_panic` (or `_or_err` below `panic_at = anything`) over
  `ValidationCfg::emit_skipping`: each check becomes `(IMPLIED[i] || check)`,
  evaluated in the usual order. The friend's `make` (or `try_make`) calls it
  (`ProtocolFriend::make_with`, `try_make_with`) and carries a doc line saying
  so.
- The integral root policy adds `(Bit, [Make])` to `implies`.
- Tests: `src/e2e/test_within.rs` `typekin_friends` (a friend `1..4` into
  `1..10 & !{3}` rejects 3; a transmuted friend value 200 passes unchecked;
  without the marker it panics; `Bit` implies `Make`, which validates),
  `src/unit/t_integral_within.rs` `typekin_diagnostics` and one diagnostic each
  in `t_bitflag`, `t_friendship`, `t_text`, compile-fail
  `TYPEKIN_FRIEND_UNPUBLISHED` and `TYPEKIN_FRIEND_LAX_SOURCE`, and the `WITHIN`
  assembly case (`typekin friend implied`, with `unmarked typekin friend` as its
  negative control).

## Consequences

- An invalid friend value built with user `unsafe` passes through unchecked
  (L19), and is UB in the target under `unsafe_code = allow` (ADR 0039).
- Removing blind trust can land at any time after Phase 0
  (`master@23254e2:PLAN_1.md` Phase 4b); AGENTS.md's blind-trust rules and its
  naming-rule example go in Phase 9, PHILOSOPHY.md's passage with them.
- [INFERENCE] Text's `Rel` on `Self` generates nothing today (`make_comparison`
  is unconditional; `master@23254e2:PLAN_9.md` B7).

## Sources

- `master@23254e2:PLAN_1.md` §3.7 (2026-11-08, reworked 2026-11-28); the user's
  answers of 2026-11-08 (L17-L20) and 2026-11-28 (Q30-Q33)
