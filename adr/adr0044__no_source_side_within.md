# ADR 0044: No source-side `Within` (cross-crate proofs declared by the source)

- Status: Rejected (not implemented)
- Date: 2026-11-29
- Related: ADR 0008 (friendship model), ADR 0013 (pointer widths), ADR 0024
  (`Within`), ADR 0034 and ADR 0038 (niche and enum storage), ADR 0035
  (messages), ADR 0039 (`unsafe_code`), ADR 0040 (`typekin` friends), ADR 0041
  (`refine`), ADR 0042 (`via`); `src/integral_within.rs` (the published
  `__TYPEKIN_WITHIN_V1_*` items, `within_read_fn`)

## Context

`friend = _(Source) -> Within` is declared on the target, which must name the
source. A target in an upstream crate cannot name a source in a downstream
crate, so consumers write `Target::try_make(source.raw())` with an error path
that cannot be taken:

```rust
// upstream crate
#[typekin::limit(domain = 1..=65_536)]
pub struct QueueCapacity(usize);

// downstream crate
#[typekin::limit(domain = 1..=1024)]
pub struct ServerCapacity(usize);
let capacity = QueueCapacity::try_make(server.raw()).expect("1..=1024 ⊂ 1..=65_536");
```

The proposal was a source-side declaration,
`#[typekin::limit(domain = 1..=1024, within = [upstream::QueueCapacity])]`, that
proves every value of the source lies in the target's published domain and emits
`impl From<ServerCapacity> for QueueCapacity` building through the target's
`_within` path, without validation.

Target-side `Within` proves inside the target's crate, with the target's own
validation, and constructs through the target's private `_within`. The
source-side form inverts that: a downstream crate proves a claim about an
upstream type it cannot see and then builds that type without validation.

## Decision

Source-side `Within` is not implemented. A downstream conversion into an
upstream wrapper validates (`try_make`), or the upstream names a type the
downstream converts through (`_(Foo) via Bar -> Within`, ADR 0042).

### Reasons

- **The target publishes the wrong set.** A `Within` proof needs an
  over-approximation of the source (every value it can hold) and an exact target
  (only the values it accepts). Every wrapper publishes only the former, as a
  source (`__TYPEKIN_WITHIN_V1_FORM`, `_TABLE`), and it is deliberately loose:

  | Target has          | It publishes                  | Read as the target's accepted set                                                                                                    |
  |---------------------|-------------------------------|--------------------------------------------------------------------------------------------------------------------------------------|
  | `refine` (ADR 0041) | the API domain `domain`       | a source within `domain` but outside `refine` is stored unvalidated: undefined behavior under `unsafe_code = allow` (U1, U2, U5, U6) |
  | `valid` callbacks   | no form, a reason             | provable only by calling the target's validation, which the 8-bit table tier does for 8-bit sources alone                           |
  | a visible field     | every raw value               | sound, proves nothing                                                                                                                |

  The source-side form would need a second published description per wrapper,
  its exact accepted domain. That reverses ADR 0041's choice that dependents see
  `domain`: `refine` becomes visible to downstream crates, and narrowing it
  breaks their builds, which ADR 0041 prevents.

- **It needs a public constructor that skips validation.** `_within` is private.
  A downstream crate could only call an exported
  `#[doc(hidden)] pub fn __typekin_within_v1_make(raw) -> Self`. A safe one lets
  any crate build invalid values without `unsafe`, which is undefined behavior
  under the default `unsafe_code = allow` (enum and pattern storage, U1's
  assumptions, `new_unchecked`). An `unsafe fn` (or an `unsafe` trait carrying
  the proof) is sound, but the target's invariant then rests on generated code
  in other crates, possibly expanded by another typekin version, and the
  target's author cannot audit who builds its values. The only hidden public
  constructor today, `__typekin_within_v1_read`, validates.

- **The hidden items become a cross-version interface.** Crates in one graph may
  use different typekin versions (semver-incompatible ones coexist). The `V1`
  constants already cross crates in the target-side direction; the source-side
  form adds the accepted-domain items and the unchecked constructor to that
  interface, so every later change of meaning needs a parallel `V2`.

- **Its diagnostics cannot be targeted.** Expanding the source sees only a path.
  Whether it names a typekin wrapper, an alias of a primitive, a `lax` type, one
  with `without = within_source`, `refine`, or callbacks is unknown at
  expansion, so the targeted diagnostics it would need become rustc's
  name-resolution errors (`no associated item __TYPEKIN_WITHIN_V1_…`) or
  constant-evaluation failures. Only a literal primitive name can be rejected at
  expansion (AGENTS.md: unsupported combinations get a targeted macro
  diagnostic).

- **The upstream domain silently becomes a compatibility promise.** Narrowing
  `domain`, adding `refine` (were it published) or a callback, or turning on
  `enforcement = lax` breaks downstream builds, each a breaking upstream release
  the upstream author cannot see coming, since nothing upstream records the
  dependents.

- **It inverts ownership of friendship.** The target decides its friends and
  their capabilities (ADR 0008; PHILOSOPHY.md, "Friendship Is an Infallible
  Contract"). The source-side form lets any downstream crate create an
  infallible, validation-skipping conversion into the target without the
  target's consent.

- **The partial variant multiplies the interface.** A `typekin`-style source
  side (validate only what is not implied) needs the target's per-conjunct
  implication items (`__TYPEKIN_IMPLIED_*`), generated today for named friends
  inside the target, as a third cross-crate interface, and its panic path would
  have to follow the target's `panic_at`.

- **The gain is small.** The cost avoided is one validation per conversion,
  which the caller writes as `try_make` and which LLVM can fold where the
  source's storage tells it the range (ADR 0038; not measured for this case).
  The `expect` is ugly, not unsound.

## Rejected alternatives

- **The proposal as written** (no opt-in, safe hidden constructor): unsound
  under `unsafe_code = allow` through any downstream caller, and unsound for
  targets with `refine`.
- **A narrow, sound source-side form:** a target-side opt-in
  (`with = within_target`) that publishes the exact accepted domain and an
  `unsafe fn` constructor; targets with `refine` or callbacks rejected at
  constant evaluation; no partial variant. Sound, and as cheap per conversion as
  target-side `Within`, but it still adds a cross-version unsafe interface,
  non-targeted diagnostics, and an upstream compatibility promise for a saving
  of one folded check. Not worth it now; this is the design to start from if the
  need returns.
- **Trusting the published API domain** as the target: unsound for `refine`
  targets, see above.
- **Rejecting only `refine` targets and keeping a safe constructor:** the safe
  constructor alone is unsound.

## Consequences

- Downstream conversions into upstream wrappers keep validating:
  `QueueCapacity::try_make(server.raw())`, with `error = Name` for a typed
  error. Where the upstream can name a type the source converts into,
  `_(Foo) via Bar -> Within` (ADR 0042) gives an infallible, proven conversion
  declared on the target.
- No wrapper publishes an accepted-domain form or an unchecked constructor; ADR
  0041's promise (dependents see `domain`; narrowing `refine` never breaks them)
  stands.

## Sources

- omp session 2026-11-29: the consequences of a source-side `Within`, and the
  user's decision not to implement it.
