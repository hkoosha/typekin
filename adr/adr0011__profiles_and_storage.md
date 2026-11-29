# ADR 0011: Profiles and storage

- Status: Accepted (implemented)
- Date: 2026-11-04
- Related: `src/zz_profile_integral.rs`, `src/integral_cfg.rs`
  (`resolve_layers`, `resolve_facet_layer`, `NonZeroPolicy`, `settle_flags`),
  `src/integral.rs` (`StoragePlan`), `src/zz_conv.rs` (`Produce`),
  `src/integral_impls.rs` (`Step`), README "Integral production and profiles",
  AGENTS "Preserve profiles, facets, and storage"; ADR 0006 (domain), ADR 0010
  (facets), ADR 0012 (point/offset, `precedes`), ADR 0013 (zero exclusion across
  widths), ADR 0015 (const)

## Context

Integral wrappers need behaviors beyond "integer-like with primitive operators":
wrapping, checked, serial-number and affine-point semantics, plus physical
representations (`NonZero*`, `Wrapping`) that give niches and keep type
information. These must compose with the existing `with`/`without` flags and
with facets without a second configuration system.

## Decision

- **Profiles are presets over flags.** `profile = NAME { settings }` clears/sets
  flags; explicit root `with`/`without` always win, regardless of order. Profile
  bodies `{}` are optional.
- **Data model:** `Profile { kind, settings, precedes }` plus one `ProfileSpec`
  row per `ProfileKind` in `PROFILES`: the arithmetic, the preset-off lists,
  whether floats and facets accept the profile, `Wrapping` storage, circularity,
  and the `precedes` default (ADR 0033, 2026-11-09). Until then it was one
  `enum Profile { Int(Int), Circular(Circular), … }` with per-variant structs,
  five of which held nothing but `settings`, and the facts were spread over
  `arithmetic()`, `preset_off()`, `from_name` and the float and facet checks.
  What the structs were for is kept: a key a profile doesn't own (e.g.
  `precedes` on `int`) is the generic `unknown attribute`, not a special-cased
  error.
- **Default ≠ `int`.** `Profiles(Vec<Profile>)`, and `is_default()` means "no
  profile given" (empty list), not "resolves to int". Bitflag's nested integral
  checks `is_default()` before resolving.
- **Ordered fold:** `profile = [a, b]` applies left to right, then root flags.
  Arithmetic is taken from the *last profile that carries arithmetic*
  (`Profiles::effective`), so `point` (no arithmetic) layers on top:
  `[circular, point]` stays primitive-wrapping.
- **Profiles:** `int` (primitive ops), `circular` (`wrapping_*`, no linear
  order, serial `precedes`), `delta` (= circular with `precedes` fixed off;
  `precedes =` rejected), `sequential` (`checked_*`, panic on overflow),
  `wrapping` (physical `Wrapping<P>`, linear order, ordinary API), `point`
  (surface only: no point+point, allows point−point), `counter` (2026-11-28:
  `sequential` without `+`, `-`, `Neg`; adds `FIRST`, `next`,
  `saturating_next`), `limit` (2026-11-28: `int` without operators, `Neg`,
  `core_int`, or fallible conversions; keeps ordering, lossless conversions, and
  comparison with the primitive; no arithmetic of its own).
- **Presets turn flags on too** (2026-11-28): `ProfileSpec::preset_on` beside
  `preset_off`, and layering resets the explicit settings of both. `counter`
  turns on `first`, `fn_next`, and `fn_saturating_next`, flags rather than
  profile-owned items like `precedes`, so other linear profiles can opt in
  (`with = fn_next`) and counters can opt out (`without = first` beside `valid`
  callbacks, which hide the lowest value). Circular profiles deny the three:
  they have no linear successor. `limit` turns `self_friend_rel` back on after
  the restricted math clears it.
- **Shorthands:**
  `#[typekin::{int,circular,delta,sequential,wrapping,point,nominal,counter,limit}(...)]`
  ≡ `integral(profile = NAME, ...)`; they cannot take `profile =` (use
  `integral` for lists); profile settings go directly in the shorthand args.
- **`produce = conv(_) -> T`** (was `out_type`): one output policy per type
  (facets may override). `_` is the required placeholder (`Self` argument
  rejected). Never absent: default is `Self(_) -> Self`, which calls nothing;
  any non-`Self` output drops assignment operators (`a op= b` can't change `a`'s
  type).
- **`produce` takes the raw result** (2026-11-28, superseding "the wrapper
  result is built and validated first, then converted"): the callback is
  `fn(Raw) -> T` and receives the operation's raw result, computed with the
  slot's arithmetic but never validated as `Self`, so neither the domain, the
  `valid` callbacks, nor `NonZero` storage reject it; the target validates. A
  point's difference is not a position: `Row(i32)` with `domain = 0..144`
  rejected `10 - 50`, and a finite `f64` point rejected `MAX - MIN`, before the
  offset type ever saw them. Below `panic_at = anything` the output is still
  `Result<T, _>`, failing only where the operation has no result (`Arithmetic`,
  `None`); such slots have no validating helper, closure proof, or "Cannot fail
  validation" doc.
- **`produce = P` outputs the raw result** (2026-11-28): naming the wrapper's
  primitive (`produce = f64` on `struct SensorValue(f64)`) behaves as
  `produce = identity(_) -> P` without the callback: the slot's arithmetic,
  `Result<P, _>` below `panic_at = anything`, no assignment operators, facets
  may override, const wherever the operator is. `Produce` is an enum (`Wrapper`,
  `Raw`, `Callback`); `Self(_) -> Self` still parses as `Wrapper`. A different
  primitive is an error at `settle` (a callback converts), as is any other bare
  path. The primitive's name was chosen because it mirrors `produce = Self`
  (both name the output type) and states the output in the declaration. Rejected
  spellings: `produce = raw` (a new keyword in a position that otherwise holds
  types) and `produce = _` (`_` already means "the argument" in `conv(_)`). No
  profile defaults to it: an unsigned point (`Row(u32)`, domain `0..144`) would
  underflow on `10 - 50`.
- **NonZero storage:** users declare the primitive; when the resolved domain
  proves zero impossible on every pointer width, the private field becomes
  `NonZero*`. `non_zero` is three-state (`NonZeroPolicy`): unset → infer;
  `with = non_zero` → add `value != 0` and require NonZero; `without = non_zero`
  → suppress storage only, domain unchanged. Facet-local `non_zero` is rejected.
- **Storage rewrite only for private fields.** `raw()`, parsing, Serde, friends
  and constructors keep primitive `P`. One `StoragePlan { raw, base, wrapping }`
  with `Base { Plain, NonZero }` is resolved once at the macro boundary, and
  every storage read (`extract`) and construction (`storage_expression`) goes
  through it, bitflag's value type, `_within` and `_blind_trust` included (ADR
  0033, 2026-11-09; a new storage kind is a `Base` arm). Combined:
  `Wrapping<NonZeroP>`.
- **Custom `or_panic` constructor + NonZero storage is an error** ("safe
  generated APIs cannot delegate structural validity to an opaque custom
  constructor").
- **Wrapping storage is wrapper-wide:** used if the effective root profile or
  any explicit facet's effective profile is `wrapping`; each slot keeps its own
  arithmetic. An overridden earlier `wrapping` layer does not force it.
  `circular`/`delta` use `Arithmetic::PrimitiveWrapping` on primitive storage;
  `wrapping` uses `WrapperWrapping`.
- **Runtime vs const:** runtime `WrapperWrapping` emits
  `Wrapping(lhs) op Wrapping(rhs)`; const lowering falls back to primitive
  `wrapping_*` (`Arithmetic::make_const_expr`).
- **`with = range`** (nightly `Step`) is rejected with `domain`, `valid`,
  `non_zero`, or a circular profile; Wrapping storage is allowed.

## Rejected alternatives

- **`ProfileConfig` + `IntProfile` split.** User: "do not make sense. Each
  IntProfile instance must be a struct instance with the fields it needs."
- **Special-case error for keys from other profiles.** User: "must give the feel
  that each enum instance has its own unique parser unaware of others."
- **Making resolved `int` report `is_default()`, or a separate
  `enum Default { Integral }` tag.** "the whole point … was that
  `default != integral`. You can't cheat by having them equate." Default will
  mean different things for bitflag and text.
- **Parse a list, select one profile.** "Do not model `profile` internally as
  one enum selected from a list; model it as an ordered sequence of profile
  applications."
- **Last profile wins wholesale.** Would make `[circular, point]` revert to
  primitive arithmetic; replaced by last-arithmetic-profile-wins.
- **Moving root `profile` into a special `self` facet.** User reverted: "Syntax
  stays the same, at resolution time it goes into default facet."
- **Generic `minimal`/`restricted` profile** to shorten TCP `without` lists.
  Most entries were redundant with `circular`; `point` names the remaining
  semantic distinction. `examples/my_tcp.rs` still deliberately uses
  `circular` + `without`, per user ("do NOT change any of its profiles").
- **Names for `delta`:** `unordered` (describes an omission, not the role),
  `no_precedes` (exposes a generator switch), `circular_offset` (repeats
  inherited behavior). `offset` was picked first on the claim `delta` doesn't
  fit unsigned; user objected, assistant conceded ("My distinction was wrong").
  `point` = position, `delta` = relative change.
- **Required `{}` bodies.** Dropped as noise; no further reason recorded.
- **`Option<SelfConverter>` for no output policy.** Replaced by required
  converter defaulting to `Self(_)`, treated as identity (now
  `Produce::Wrapper`).
- **`Self` as converter argument.** Replaced by `_`; "the code is correct not
  the plan".
- **Declaring `struct Id(NonZeroU32)`, or inferring nonzero from `valid`
  callbacks.** Callbacks are opaque; a primitive field plus validation gives no
  `Option<T>` niche. Requirement: "if the effective domain excludes zero, we
  will use a NonZero* type."
- **`non_zero` as plain boolean / `without = non_zero` weakening the domain.**
  Storage and semantics are separate concerns.
- **Rewriting public fields.** Silently changes a public type and lets consumers
  depend on storage internals.
- **Mandatory `Wrapping` storage for `circular`.** First plan did this; user
  correction: "No, not mandatory Wrapping storage for circular profile. Only for
  wrapping profile." Forced the `PrimitiveWrapping`/`WrapperWrapping` split.
- **`wrapping` as an alias of circular, or omitting physical `Wrapping`.**
  Keeping real `Wrapping` preserves semantic type information and leaves room
  for Rust-specific optimizations.
- **Per-slot storage.** One Rust type has one field representation.
  **Sticky wrapping** (any historical wrapping layer forces storage): layering
  decides effectiveness.
- **Decorative `Wrapping` field with primitive `wrapping_*` everywhere.** Would
  not express the standard-wrapper semantics. Const keeps primitive lowering
  [INFERENCE: std `Wrapping` operators are not const].
- **`Step` for validated/nonzero/circular types.** "`Step`'s successor laws
  cannot be upheld" with validation holes or wraparound.
- **Circular profiles dropping their linear conversions** (`into_*`, `Into`,
  `try_into_*`), as they drop ordering (2026-11-29). A conversion yields the
  value's representation (a sequence number's wire integer), not an order, and
  `raw()` stays either way, so dropping them would remove convenience without
  preventing linear use. The user saw no value in dropping them.

## Consequences

- One global output policy per type at root; mixed point/offset outputs need
  facets (ADR 0010).
- Bitflag's nested `integral` rejects `produce` (primitive form included) and
  non-default profiles.
- Internal names lag public ones (`ty_out` for `produce`).
- NonZero inference depends on the domain prover being exact across 16/32/64-bit
  (ADR 0013); unprovable domains silently keep primitive storage.
- README macro inventory near line 47 omits `point`.

## Amendment 2026-11-28: `master@23254e2:PLAN_1.md` (implemented, Phases 3 and 7)

- Profiles describe numbers only: who checks is `enforcement`, and whether a
  failure panics is `panic_at` (ADR 0036).
- Storage precedence, one storage type per wrapper: enum, `NonZero`, niche (ADR
  0034, not implemented), `Wrapping` (ADR 0038). `with = narrow_storage` is an
  alternative to enum storage that changes `size_of`.
- `_blind_trust` in the `StoragePlan` passage above is gone (ADR 0040);
  `StoragePlan` also has `Base::Enum` and a narrower field.

## Sources

- omp sessions 01a173b7 (2026-10-25), 01a178e8 (2026-10-26)
- omp session 01a16f65 (2026-10-24)
- omp sessions 01a173f8 (2026-10-25), 01a15306 (2026-10-19), 01a179dd
  (2026-10-26)
- commits f36e8d5 (singular keys, optional bodies), 05ab17b (`produce`),
  3cf8dc1, c790a42 ("profiles accepts list"), e9b5728/74f88d8 (`preset_off`)
