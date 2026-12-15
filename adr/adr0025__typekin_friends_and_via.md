# ADR 0025: `typekin` friends and `via`

- Status: Accepted (implemented)
- Date: 2026-11-28 (revised 2026-12-10; 2026-12-14: implied checks skipped only for vouched sources)
- Related: `typekin-macros/src/zmachinery/zz_friend.rs` (`Friend::typekin`, `Friend::via`, `Friend::domain_source`,
  `parse_typekin_marker`, `parse_via`, `check_typekin`, `check_via`, `CapabilityPolicy::typekin`,
  `CapabilityPolicy::via`, `TryMakeWith::Own`), `typekin-macros/src/integral/within.rs` (`check_typekin_targets`,
  `make_typekin_friends`, `typekin_implied`, `typekin_constructor`, `typekin_doc`, `within_conversion`, `within_doc`),
  `typekin-macros/src/integral/friend.rs` (`protocol_friend`, `friend_constructors`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`Validation`), `typekin-macros/src/text/maker.rs` (`typekin_implied`,
  `typekin_implied_declared`, `typekin_owner_checks`), `typekin-macros/examples/my_within.rs`,
  `typekin-macros/src/ztests/e2e/fx_within.rs`, `typekin-macros/src/ztests/e2e/test_within.rs`,
  `typekin-macros/src/ztests/unit/t_integral_within.rs`, `typekin-macros/src/ztests/e2e/fx_compile_fail.rs`,
  PHILOSOPHY.md "Friendship Is an Infallible Contract"; ADR 0003, ADR 0006, ADR 0008, ADR 0011, ADR 0012, ADR 0018, ADR
  0024, ADR 0026, ADR 0027, ADR 0028, ADR 0030, ADR 0031, ADR 0032, ADR 0033, ADR 0040

## Context

Construction through a friend validates the friend's converted value (ADR 0024). Often typekin already knows the
friend's domain, because the friend is itself a typekin type, and validation repeats work the friend's own validation
did. `Within` (ADR 0026) covers a friend whose whole domain lies inside the target's: it constructs without validation.
Nothing covered partial overlap, where the friend's domain guarantees some of the target's checks but not all.

A second gap: a friend that is neither a typekin type nor a primitive has no published domain. Typekin cannot read one
(a proc macro sees only its own item, and the friend's values are whatever its code allows), so such a friend can never
be a `Within` source and, under the `checked` profile, always loses `of` (ADR 0008). Such a friend often already
converts into a typekin type (a sensor reading into a `Percent`, a parsed field into a `Port`), and that conversion is
where its values are checked, by the typekin type's own validation.

## Decision

### The `typekin` marker

- **A marker on the friend declaration, outside the capability list**: `friend = typekin _(Percent) -> Make`. It says
  the friend is a typekin type whose generated, published domain lets construction skip what that domain implies. It is
  a property of the friend, not a capability: it grants nothing by itself and changes how `Make` constructs, including
  the `Make` that `Math` and `Bit` imply (ADR 0024). `typekin::conv(Source)` and `typekin(Source)` are conversion paths,
  not the marker.

  ``` rust
  // `Percent`'s domain implies `..=100`; only `1..` is still checked.
  #[typekin::integral(domain = 1..=100, friend = typekin _(Percent) -> Make)]
  pub struct Score(u8);
  ```

- **Sites.** Integral targets (with their profile entry points and bitflag value types' nested `integral = [..]`) and
  text targets accept it. Floats and standalone `friends` reject it ("`typekin` friends need an integer or text
  target"), the bitflag root too ("bitflag root friends do not construct; declare a `typekin` friend in
  `integral = [friend = ...]`", ADR 0028).

- **Diagnostics** (at the marker or the conversion):

  - a primitive friend: "a primitive friend's domain is its whole type; remove `typekin`";
  - an explicit conversion: "a `typekin` friend converts through the source's raw value; write `_(Source)`". An integral
    source converts through its own raw value (`raw()`, after `via`'s `Into`), never its `Into`, which a user `From`
    could make anything; the value is cast to the target's raw type only after `make` and `try_make` test that it fits,
    failing as an invalid value otherwise, so a truncated value is never what gets validated. A friend that also
    compares or computes (`Rel`, `Math`, `Bit`) must convert exactly: `__TYPEKIN_IMPLIED_{n}` fails to evaluate where
    the source can hold a value outside the target's raw type (`Wide -> Narrow is lossy: value outside u8: 256`), and a
    generic target evaluates it in the conversion. A text source converts through `into_inner`;
  - `Within` beside it: "`Within` already reads the friend's domain; remove `typekin`";
  - a friend without `Make`: "`typekin` changes how `Make` constructs; give the friend `Make`, `Math` or `Bit`";
  - the target itself: "a type always admits its own values; remove `typekin`".

- **A source must publish its domain.** Every typekin integer type publishes its `WITHIN_*` items and every text type
  its `TEXT_*` items (ADR 0026, ADR 0030), and implements `typekin::proof::Published`; an integral target's friend
  without them (no typekin type, or a float wrapper) fails to compile at the marker (`no associated item named
  WITHIN_…`, the trait bound `X: Published` is not satisfied, and `no method named raw` where it has no `raw()`).

### Integral: per-conjunct implication

- **The target's validation splits into its top-level checks** (`Validation`): each `valid` callback, then each
  top-level conjunct of the domain (`domain = 1..10 & !{3}` has two). For friend `n` the target holds a hidden constant
  `__TYPEKIN_IMPLIED_{n}: &[bool]`, one entry per check, per pointer width where the checks differ (ADR 0003): whether
  every value the source can hold passes that check.
  - From an 8-bit source's published table (ADR 0026), exactly, for every check that is const-callable (callbacks
    included when the validation is `const`), in validation's order: each conjunct on every value the target's raw type
    holds (the range test rejects the others first), each callback only on values every conjunct and every earlier
    callback passed, so a callback never sees a value validation would not hand it.
  - Otherwise from the source's published form against each conjunct's form, with the shared `Within` subset check (ADR
    0026); callbacks stay checked. A source whose form is opaque (callbacks, lenses) gets nothing beyond its table.
  - Non-generic targets force the constants during `cargo check`, as `Within` proofs are.
- **Construction skips exactly the implied checks.** `_typekin_{n}` is the target's validating constructor (`_or_panic`,
  or `_or_err` under `checked`) with each check emitted as `((vouched && IMPLIED[i]) || check)`, `vouched` being
  `typekin::proof::vouched::<Source>()` (Trust, below), evaluated in the usual order; rustc folds the constants. The
  friend's `make` calls it, and without `checked` its `try_make` calls the reporting twin
  `_typekin_try_{n}` (ADR 0024, `TryMakeWith::Own`), so `try_of` skips the same checks. The friend's `make` carries a
  doc line: "Skips each check of the target implied by the source's domain." (with `via`: "Converts into `Percent`, then
  skips each check of the target implied by its domain.")
- **Nothing has to be contained.** Partial overlap is the point: `Sparse(domain = 1..10 & !{3})` with
  `typekin _(Small) -> Make`, `Small` being `1..4`, skips `1..10` and still rejects 3
  (`Sparse: value not in 1..10 & !{3}`). Full containment with nothing left to check is `Within` (ADR 0026).
- **Which domains:** the source's published API domain against the target's accepted checks, which is sound under
  `refine` on either side (ADR 0006).

### Text: implied literal domain or declarative constraints

- `friend = typekin _(Source) -> Make` (`Make` only; ADR 0030), `Source` a typekin text type. The friend converts
  through `Source::into_inner`, then into the target's owner (ADR 0031, which also rejects an owned source of a
  `&'static str` target).
- The target holds one constant per friend, `__TYPEKIN_TEXT_IMPLIED_{n}: bool`, which `cargo check` evaluates:
  - a target with a literal `domain`: every literal of the source's published literal domain (`TEXT_VALUES`) lies in the
    target's;
  - a target with declarative constraints (ADR 0032): the source's published length bounds (`TEXT_LENGTH`) lie in `len`
    and each of its character ranges (`TEXT_CHARS`) lies in one target range (the target's ranges are maximal, so that
    is exactly containment), or every literal of the source's published domain passes the target's declarative check;
  - otherwise `false`.
- What the constant implies is the declarative part only. When it holds, the friend's `make` skips it and still runs
  `parsed` and the `valid` callbacks, which are never implied (ADR 0033), panicking with the friend message; otherwise
  it validates fully (`Pigment: friend value not in …`).
- `via` is not accepted on text (below).

### `via`: proving a friend through a type it converts into

- **Grammar.** `friend = _(Foo) via Bar -> Within`: `via Type` between the source and the capabilities, also in
  bracketed lists and with a capability list (`_(Foo) via Bar -> [Within, Rel, Math]`). `via` is a contextual word and,
  like `typekin`, a property of the friend.

  ``` rust
  #[typekin::integral(domain = ..=255, friend = [
      _(Percent) -> Within,
      _(u8) -> Within,
      _(Reading) via Percent -> Within,
  ])]
  pub struct Byte(u16);
  ```

- **Meaning.** `Foo` converts into `Bar` with `Into` (`impl From<Foo> for Bar` suffices), and `Bar`'s domain stands for
  `Foo`'s. The seal conversion is `Foo → Bar → raw`: `Bar`'s raw value exactly as a friend `_(Bar)` reads it. Every
  capability (construction, `Rel`, `Math`, `Bit`) goes through that one conversion.

- **With `Within`.** The `Within` proof of `Bar` against the target decides, unchanged (ADR 0026): a wrapper `Bar` in an
  associated constant rustc evaluates (forced during `cargo check` for non-generic targets, in the conversion for
  generic ones), a primitive `Bar` at expansion. Its messages name the friend as `Foo via Bar`; the "Cannot fail
  validation" doc line says that `Foo` converts into `Bar`. Holding `Within`, a `via` friend keeps `of` under `checked`
  (ADR 0008).

- **With `typekin`.** `typekin _(Foo) via Bar -> Make` converts into `Bar`, then as a `typekin` friend `_(Bar)` would,
  and skips each check `Bar`'s published domain implies (`__TYPEKIN_IMPLIED_{n}` reads `Bar`'s items); its doc line
  reads "Converts into `Bar`, then skips each check …".

- **With `Rescale`.** `_(Foo) via Bar -> Rescale` converts into `Bar` and rescales `Bar`'s hull (ADR 0027).

- **Primitive `via` types.** `_(Level) via u8 -> Within` needs `Level: Into<u8>`, decided at expansion as
  `_(u8) -> Within` is. A float `via` type is rejected as a float `Within` source is. A primitive `via` type beside
  `typekin` is the primitive-friend error above.

- **Diagnostics** (at the `via` type or the conversion):

  - neither `Within`, `Rescale`, nor `typekin`: "`via` reads the domain of the type it names; give the friend `Within`
    or `Rescale`, or mark it `typekin` with `Make`";
  - an explicit conversion: "`via` names the conversion: the friend converts into `Bar` with `Into`; write
    `_(Foo) via Bar`";
  - a primitive friend: "a primitive friend has a domain of its own; remove `via`";
  - `via` the friend itself: "the friend converts into itself; remove `via`";
  - `via` the target (`Self` or its own name): "a type is always within itself; `via` must name another type" and, for a
    `typekin` friend, "a type always admits its own values; `via` must name another type";
  - floats, text, and standalone `friends` ("`via` friends need an integer target"), and the bitflag root ("bitflag root
    friends do not construct; declare a `via` friend in `integral = [friend = ...]`"). Bitflag value types take `via` in
    their nested `integral = [..]`, as they take `Within`.

### Trust

- **The friend's published domain is trusted only where the friend vouches for it.** A source vouches by implementing
  the `unsafe trait typekin::proof::Vouched` (ADR 0026), which every typekin type does under the default
  `unsafe_code = allow` (U8, ADR 0011); under `deny`, or for a hand-written look-alike with the same inherent items,
  the source is unvouched and the target validates fully (`try_of` reports, `of` panics), so a look-alike cannot skip
  validation from safe code. A vouched source's domain is not re-checked, even when user `unsafe` code built an invalid
  friend value. Through `via`, whatever `Into` returns is a `Bar`, trusted as any `Bar` is. A value built outside a
  vouched domain passes unchecked: undefined behavior under the default `unsafe_code = allow`, an invalid value in the
  target under `deny` (ADR 0011); `_within`'s `debug_assert!` still catches it in debug builds for `Within` friends.
- **`Vouched` is not blind trust** (Rejected alternatives): blind trust let a *friend capability* accept any value on
  the friend author's word; `Vouched` is the *source's* `unsafe` promise that facts typekin generated about it hold,
  written (and linted by `unsafe_code`) at the source, and skipping still needs a proof over those facts.
- One limit: the safe storage path still tests zero for `NonZero` storage, which LLVM folds where the friend's storage
  says the value is not zero (ADR 0012; `unsafe_code = allow` removes it).

## Rejected alternatives

- **Blind trust.** Implemented first and removed in every family: the `unsafe` friend capability (an `unsafe trait`
  protocol, implying `Make`, skipping that friend's validation), `with_blind_trust` with its `_blind_trust` constructors
  and their visibility rule, and their diagnostics (`Within` beside `unsafe`; "`Within` proves what `unsafe` trusts; use
  one"). It accepted any value unvalidated on the friend author's word; the marker keeps only the trust a published
  domain justifies.
- **The marker as a capability.** It changes how other capabilities construct; it grants nothing by itself.
- **Requiring containment.** That is `Within`; partial overlap still saves the implied checks.
- **Checking a trusted friend's domain anyway.** Repeats the work the marker exists to skip.
- **The `typekin` marker on primitives.** A primitive's domain is its whole type; there is nothing to skip.
- **An explicit conversion beside `typekin`.** A function returning a raw value says nothing about that value; only the
  source's own raw value carries its domain.
- **Reading `Foo`'s domain from `Foo`.** A type that is no typekin type publishes none, and typekin cannot see its item.
- **A runtime check in `of` for such friends.** `of` would then panic under `checked`, which ADR 0008 forbids; `try_of`
  already is that check.
- **`via` with a user conversion function.** The conversion is `Into`, so that the proven type is the type the
  conversion returns; a function returning a raw value would say nothing about the value.
- **`via` implying `Within`.** `via` also serves `typekin` and `Rescale` friends; the capability stays written.
- **`Bar` as the target itself.** The friend would convert into the target directly; `Into` already is that conversion.
- **Text implication for literal-domain targets only.** Implemented first, while length and character rules were
  hand-written callbacks typekin could not compare. The declarative constraints (ADR 0032) and the published
  `TEXT_LENGTH`/`TEXT_CHARS` decide containment for constrained targets too.

## Consequences

- A friend whose domain typekin knows constructs with only the checks its domain leaves open, and under `checked` a
  friend that converts into a typekin type keeps `of` without trust beyond `Within`'s.
- An invalid friend value built with user `unsafe` passes through unchecked (ADR 0011).
- A `via` friend costs `Foo`'s `Into` plus the target's `Within` or `typekin` construction; the proof or implication
  constants are evaluated during `cargo check`.
- Tests: `test_within.rs` (`typekin_friends`: a friend `1..4` into `1..10 & !{3}` rejects 3, a transmuted friend value
  200 passes unchecked, without the marker it panics, `Bit` implies a validating `Make`, `try_of` skips the same checks;
  `typekin_text_friends`; `via_friends`: construction, `Rel`, a generic target, a primitive `via` type, a bitflag value,
  `typekin` via; `typekin_raw_values`: the raw value and never a user `Into`, with and without `via`, a wider source's
  value that does not fit is rejected; `table_tiers`: a 128-bit target, a callback indexing a table), `test_panic_at.rs`
  (`via` friends keep `of` under `checked`), `t_integral_within.rs` (`typekin_diagnostics`, `via`), one rejection each
  in `t_bitflag.rs`, `t_friendship.rs`, and `t_text.rs`, the compile-fail cases `TYPEKIN_FRIEND_UNPUBLISHED`,
  `TYPEKIN_FRIEND_LOSSY`, and `WITHIN_VIA_OUTSIDE_DOMAIN`, and the assembly case `typekin friend implied` with
  `unmarked typekin friend` as its negative control (ADR 0040).
