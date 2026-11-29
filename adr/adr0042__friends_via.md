# ADR 0042: Friends `via` a typekin type

- Status: Accepted (implemented)
- Date: 2026-11-29
- Related: `src/zz_friend.rs` (`Friend::via`, `Friend::domain_source`,
  `parse_via`, `check_via`, `CapabilityPolicy::via`), `src/integral_within.rs`
  (`plan_within`, `within_conversion`, `within_doc`, `typekin_implied`,
  `check_typekin_targets`), `src/integral_friend.rs` (`protocol_friend`),
  `src/friendship.rs`, `examples/my_within.rs`; ADR 0008 (friendship), ADR 0024
  (`Within`), ADR 0028 (`panic_at`), ADR 0040 (`typekin` friends)

## Context

Below `panic_at = anything`, `of` takes only friends whose `make` cannot fail:
the `Within` friends (ADR 0028). Every other friend goes through `try_of`. A
friend that is neither a typekin type nor a primitive has no published domain,
so it can never be a `Within` source and always loses `of` there. Typekin cannot
read such a type's domain: a proc macro sees only its own item, and the friend's
values are whatever its own code allows.

Such a friend often already converts into a typekin type: a sensor reading into
a `Percent`, a parsed field into a `Port`. That conversion is where the friend's
values are checked, by the typekin type's own validation.

## Decision

- **Grammar.** `friend = _(Foo) via Bar -> Within`: `via Type` between the
  source and the capabilities, also inside bracketed friend lists and with a
  capability list (`_(Foo) via Bar -> [Within, Rel, Math]`). `via` is a
  contextual word, not a capability: it is a property of the friend, like the
  `typekin` marker (ADR 0040).
- **Meaning.** `Foo` converts into `Bar` with `Into` (so
  `impl From<Foo> for Bar` suffices), and `Bar`'s domain stands for `Foo`'s. The
  seal conversion is `Foo → Bar → raw`: `Bar`'s raw value exactly as a `Within`
  friend `_(Bar)` reads it, cast losslessly once proven. Construction, `Rel`,
  and `Math` all go through that one conversion.
- **Proof.** The existing `Within` proof of `Bar` against the target decides,
  unchanged: a wrapper `Bar` in an associated constant rustc evaluates (forced
  during `cargo check` for non-generic targets, in the conversion for generic
  ones), a primitive `Bar` at expansion. Its messages name the friend as
  `Foo via Bar`; its "Cannot fail validation" doc line says that `Foo` converts
  into `Bar`.
- **Primitive `via` types.** Allowed: `_(Level) via u8 -> Within` needs
  `Level: Into<u8>`, and the primitive verdict is decided at expansion as for
  `_(u8) -> Within`. A float `via` type is rejected as a float `Within` source
  is.
- **`panic_at`.** A `via` friend holds `Within`, so below `panic_at = anything`
  it implements the `Within` protocol trait, whose `make` builds through
  `_within`, and keeps `of`. `try_of` still takes it too.
- **`typekin` friends take `via`.** `typekin _(Foo) via Bar -> Make` converts
  into `Bar`, then as a `typekin` friend `_(Bar)` would (`Bar`'s lossless `Into`
  of its raw type), and skips each conjunct `Bar`'s published domain implies
  (`__TYPEKIN_IMPLIED_{n}` reads `Bar`'s constants). It reuses the
  implied-conjunct machinery unchanged.
- **Capabilities.** Exactly those allowed today: `Within` with what may stand
  beside it (`Rel`, `Math`, `Bit`, and the `Make` it implies), or `typekin` with
  `Make`, `Math`, or `Bit`. A `via` friend with neither `Within` nor `typekin`
  is an error at the `via` type.
- **Diagnostics.** `via` beside an explicit conversion
  (`conversion(Foo) via Bar`; `via` names the conversion), on a primitive friend
  (it has a domain of its own), into the friend itself, and naming the target
  (`Self` or its own name) are errors. Facets, floats, text, the bitflag root,
  and standalone `friends` reject `via` at the `via` type, by
  `CapabilityPolicy::via` (`friends` at parse, as it rejects `typekin`). Bitflag
  value types take `via` in their nested `integral = [..]`, as they take
  `Within`.
- **Trust.** Nothing beyond the existing `Within` trust of a typekin source:
  whatever `Into` returns is a `Bar`, and a `Bar` is trusted to hold a valid
  value (ADR 0040). A `Bar` built outside its domain by user `unsafe` code is
  not checked again in release builds: the target stores it, which is undefined
  behavior under the default `unsafe_code = allow` (ADR 0039); `_within`'s
  `debug_assert!` still catches it in debug builds.

## Rejected alternatives

- **Reading `Foo`'s domain from `Foo`.** A type that is no typekin type
  publishes none, and typekin cannot see its item.
- **A runtime check in `of` for such friends.** `of` would then panic below
  `panic_at = anything`, which ADR 0028 forbids; `try_of` already is that check.
- **`via` with a user conversion function.** The conversion is `Into`, so that
  the proven type is the type the conversion returns; a function returning a raw
  value would say nothing about the value.
- **`via` implying `Within`.** `via` also serves `typekin` friends; the
  capability stays written.
- **`Bar` as the target itself.** The friend would convert into the target
  directly; `Into` already is that conversion.

## Consequences

- Below `panic_at = anything`, a friend that converts into a typekin type keeps
  `of` without trust beyond `Within`'s.
- The conversion's cost is `Foo`'s `Into` plus target-side `Within`: `_within`
  and the cast, the proof constant evaluated during `cargo check`.
- Tests: `src/e2e/test_within.rs` `via_friends` (construction, `Rel`, `Math`, a
  generic target, a primitive `via` type, a bitflag value, `typekin` via),
  `src/e2e/test_panic_at.rs` (`of` kept at `panic_at = arithmetic`, the same
  friend without `via` losing it), `src/unit/t_integral_within.rs` `via` (each
  diagnostic, the conversion, proof, and doc tokens) and one diagnostic each in
  `t_bitflag`, `t_friendship`, `t_text`, and the compile-fail case
  `WITHIN_VIA_OUTSIDE_DOMAIN`.

## Sources

- omp session 2026-11-29: the user's choice of `_(Foo) via Bar -> Within` for
  friends that are neither typekin types nor primitives.
