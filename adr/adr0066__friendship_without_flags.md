# ADR 0066: Friendship and proof sources without flags

- Status: Accepted
- Date: 2026-12-10
- Related: `typekin-macros/src/integral/friend.rs` (`BUILTIN_RULES`, `protocol_capabilities`, `protocol_trait_used`,
  `own_friendship`), `typekin-macros/src/integral/profile.rs` (`ProfileSpec::primitive`),
  `typekin-macros/src/integral/cfg.rs` (`Cfg::primitive`), `typekin-macros/src/integral/within.rs`
  (`make_within_source`), `typekin-macros/src/packed.rs` (`integral_cfg`); supersedes the flag parts of ADR 0008, ADR
  0011, ADR 0018, ADR 0024, and ADR 0058

## Context

Eleven integral flags configured plumbing rather than API: `self_friend_make`, `self_friend_math_ops`,
`self_friend_math_bit`, and `self_friend_rel` granted the wrapper's own primitive its built-in capabilities;
`friend_seal`, `friendzone_seal`, and the four `friendzone_friend_*` flags declared the parts of the friend protocol;
`within_source` published the items `Within`, `typekin`, and `Rescale` proofs read. Turning off a protocol part was
allowed only when nothing used it (`reject_broken_protocol`, about 110 lines), so those flags could only remove what was
unused anyway. The profiles used the `self_friend_*` flags as presets (the restricted profiles cleared them, `limit` set
`Rel` again), and `packed` used the protocol flags to keep only what it needs. The owner's review: cut them.

## Decision

- The wrapper's own primitive gets `Math`, `Bit` (integers), and `Rel` by default. Each profile row says what it leaves
  (`ProfileSpec::primitive`: `None` keeps the earlier grant, `int` and `wrapping`; `Some(&[Rel])` for `limit`;
  `Some(&[])` for the other restricted profiles), layered in profile order into `Cfg::primitive`. An unvalidated
  wrapper's primitive, and every primitive that casts into it safely, also gets `Make`; the wrapper is its own `Make`
  friend where `of` exists.
- A declared friend only adds: `friend = _(u8) -> Math` gives a `sequential` or `saturating` type `+ u8` again. Nothing
  removes a built-in capability. (The owner chose this over letting a declaration of the primitive replace the default.)
- The protocol emits a capability trait exactly where something uses it: a friend holding the capability, an operator
  slot dispatching on its friends, or `of` (`Make`); `Within` and `Rescale` where a friend holds them. The seal is
  declared where a trait or the wrapper's own friendship needs it. `reject_broken_protocol` and its diagnostics are
  gone.
- Every integer wrapper publishes the `Within` source items, `nominal` and `version` included; floats publish none.
  `packed` sets `Cfg::primitive` empty: its raw integer is no field value.

## Consequences

- `u8 == Percent` (the reversed `Rel` impls) cannot be turned off on an `int` type; a type that must not have them uses
  a restricted profile, which grants nothing, and declares what it wants.
- Types whose friends or operators never use a capability no longer carry its public trait (a `sequential` type without
  `Rel` friends has no `{Type}Rel`).
- A user item named like a published proof item (`WITHIN_RAW`, …) collides; rename it.
- `nominal` values can now be `Within`, `typekin`, and `Rescale` sources, as their raw value already was through
  `raw()`.

## Rejected alternatives

- **A declared primitive replaces the default** (`_(u8) -> []` for none). It would keep an escape from the reversed
  comparisons, at the price of `friend` meaning "add" for every type but one.
- **Keep `within_source` for collisions.** Renaming a user item is the cheaper fix, and the flag was the only reason
  `nominal` needed a special case.
