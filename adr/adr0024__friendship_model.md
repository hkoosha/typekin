# ADR 0024: Friendship model

- Status: Accepted
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-17: overlays set the primitive's capabilities as layers)
- Related: `typekin-macros/src/zmachinery/zz_friend.rs` (`Friend`, `Capability`, `CapabilityPolicy`, `Protocol`,
  `Protocol::provides`, `Construction`, `Reporting`, `TryMakeWith`, `custom_make`, `custom_try_make`, `emit_protocol`,
  `assert_copy`), `xscript/shared_bench/bench.py`, `typekin-macros/src/integral/friend.rs` (`BUILTIN_RULES`,
  `fix_friendship`, `add_safe_cast_make_friends`, `protocol_capabilities`, `protocol_trait_used`, `own_friendship`,
  `protocol_friend`, `friend_constructors`), `typekin-macros/src/integral/overlay.rs` (`OverlaySpec::primitive`),
  `typekin-macros/src/integral/cfg.rs` (`Cfg::primitive`, `Cfg::without_of`), `typekin-macros/src/integral/items.rs`
  (`make_fn_conv_of`, `fn_conv_try_of`, `make_try_make_friend`), `typekin-macros/src/packed.rs` (`integral_cfg`),
  `typekin-macros/src/friendship.rs` (`FriendsName`, `Scope`, `emit_constructor`, `emit_friendship`),
  `typekin-macros/src/text/maker.rs` (`make_friendship`), `typekin-macros/examples/my_friend.rs`,
  `typekin-macros/examples/my_friendship.rs`, `typekin-macros/examples/my_friendships.rs`,
  `typekin-macros/src/ztests/unit/t_friendship.rs`, `typekin-macros/src/ztests/e2e/test_friendship.rs`, PHILOSOPHY.md
  "Friendship Is an Infallible Contract"; ADR 0001, ADR 0003, ADR 0004, ADR 0007, ADR 0008, ADR 0010, ADR 0012, ADR
  0013, ADR 0014, ADR 0018, ADR 0019, ADR 0020, ADR 0022, ADR 0025, ADR 0026, ADR 0027, ADR 0028, ADR 0029, ADR 0030,
  ADR 0038, ADR 0040

## Context

A wrapper needs to say which other types may construct it and take part in its operators and comparisons, and how each
of them becomes the wrapper's value. Rust's `From`/`Into` gives one global edge per type pair and carries no
permissions: a global `Into<u32> for Source` cannot say that `Source` feeds `TargetA`'s `u32` one way and `TargetB`'s
another, and `From` grants construction only, not arithmetic or comparison. Every family (integral, float, bitflag,
text) needs the same machinery, and crates outside typekin want it for their own types.

Friendship converts indirectly through a relation (PHILOSOPHY.md):

``` text
Source -> Target's relation -> Target
```

The target owns relation-to-target construction; each friend only supplies the target's relation.

## Decision

### The protocol

- **A full protocol, not a marker trait.** Each target gets a relation type (the value a friend converts to: an
  integral's raw primitive, a text's owner), a seal trait, and one capability trait per capability that extends the
  seal. Friends implement these traits. A typekin family emits them inside the item's `const _: () = { .. }` scope
  (`zz_lib::lint_scope`, ADR 0001), so nothing outside can name the traits or add impls; the generic constructors that
  bound on them carry `#[allow(private_bounds)]`.

- **Under `with = external` the traits are the facet crate's** (`facet::Seal<W, Token>`, `facet::TryMake`, `facet::Make`, `facet::Math`, …;
  ADR 0038), generic over the target and a zero-sized `Token` the scope declares instead. Nothing outside can name the
  token, though a downstream type may implement a capability for every token. The relation is the target's
  `Typekin::Raw`. For the target itself and ordinary lossless primitive friends, one `Grant<(Token, Source)>` on the
  target selects the facet impls. A custom conversion or constructor keeps its own impls for that source alone.

- **Conversions consume.** The seal's method is `fn conversion(self) -> Relation`. There is no blanket `&T`/`&mut T`
  forwarding: a non-`Copy` friend (a text friend producing a `String`) is spent, and allocation stays with the caller.
  `Copy` friends work by copying.

- **Infallible contract.** A friend's conversion cannot fail. Construction through a friend validates the converted
  relation and panics when validation rejects it: the declared contract was broken. A friend's `make` is "infallible by
  contract, not mathematically total". Expected rejection belongs in caller-written `TryFrom`/`TryInto`, or in `try_of`
  (below), which reports what the type's own `try_make` reports.

- **Grammar** ("as if defining an fn"): `friend = DECL | [DECL, ...]`, where `DECL` is `conversion(Source)` (a path to a
  function `fn(Source) -> Relation`) or `_(Source)` (the implicit conversion), optionally followed by `-> Capability` or
  `-> [Capability, ...]`:

  ``` rust
  #[typekin::integral(domain = 1..=100, friend = [
      _(u8) -> Rel,
      sample_value(Sample) -> Make,
      _(Reading) -> [Math, Rel],
  ])]
  pub struct Percent(u16);
  ```

  - `_(Source)` converts an integer primitive (and any primitive into a float target) with `as`, and anything else with
    `Into<Relation>`; a written conversion is always called, never replaced by `as`. Integral also accepts
    `self(Primitive)`, which converts as `_(Primitive)` does. A bare `_` is not a declaration; `Self(T)` is an error
    pointing to `_(T)` ("friend implicit conversion is `_(Type)`, not `Self(Type)`").
  - An integer primitive converted with `as` must be exact at every pointer width (`can_safe_cast_to`) to be a `Rel`,
    `Math`, or `Bit` friend, else that is an error at the capability
    (`` u16 -> u8 is lossy; primitive `Rel` friends must convert exactly ``), as for floats (ADR 0004). A lossy one may
    be a `Make` friend: `make` and `try_make` test its value against the raw type's range before the `as` and fail on it
    as on an invalid value, so `0x1_0000_0007u64` is never stored as 7 (a type without validation whose `error = Name`
    has no `Invalid` variant rejects such a friend at expansion).
  - Integral and float default an omitted capability list to `Math`; text and the bitflag root to none. At a family site
    (integral, float, text, bitflag), a friend that grants nothing (`-> []`, or an omitted list where the default is
    none) is an error at the friend, and so is a friend declared twice, at the second declaration (ADR 0022); standalone
    `friends` accepts `-> []` (every friend gets `Make`) and merges a repeated source (below).
  - The `typekin` marker before a declaration and `via Type` after its source are properties of the friend, not
    capabilities (ADR 0025).

### Capabilities

+------------+-------------------------------------------------------------------------+------------------------------+
| Capability | Meaning                                                                 | Implies                      |
+============+=========================================================================+==============================+
| `Make`     | `of(friend)`/`try_of(friend)` construct the target from the friend's    | —                            |
|            | converted value, validated                                              |                              |
+------------+-------------------------------------------------------------------------+------------------------------+
| `Math`     | the friend is a right-hand side of the arithmetic operators             | `Make`, `Bit` (integral);    |
|            | (`+ - * / %` and their assignments)                                     | `Make` (float)               |
+------------+-------------------------------------------------------------------------+------------------------------+
| `Bit`      | the friend is a right-hand side of `& \| ^` and their assignments       | `Make` (integral, bitflag    |
|            |                                                                         | value types)                 |
+------------+-------------------------------------------------------------------------+------------------------------+
| `Rel`      | the target compares with the friend: `==`, `!=`, `<`, `<=`, `>`, `>=`;  | —                            |
|            | the friend must be `Copy`                                               |                              |
+------------+-------------------------------------------------------------------------+------------------------------+
| `Within`   | `Make` without validation, once a proof shows every friend value inside | `Make`                       |
|            | the target's domain (ADR 0026)                                          |                              |
+------------+-------------------------------------------------------------------------+------------------------------+
| `Rescale`  | the friend's hull mapped linearly onto the target's (ADR 0027)          | —                            |
+------------+-------------------------------------------------------------------------+------------------------------+

- **A capability implies `Make` only where it already reaches the friend's value through valid operations**, so `Make`
  adds no power. `0 + friend` or `1 * friend` already builds the friend's value, and so do `0 | friend`, `0 ^ friend`,
  or `!0 & friend`; that `Make` validates like any other. The identity argument would need the identity (0, 1 or all
  ones) to be valid in the target's domain; `Math` implies `Make` without that condition, since the implied `Make`
  validates either way. `Rel` implies nothing: comparing is not producing, and a type that compares with the wrapper
  need not be one it is built from ("Do not grant operations merely because a conversion exists"). `Within` only changes
  how `Make` constructs. `Rescale` implies nothing: `of` would cast the source, not scale it. The bitflag root's `Bit`
  implies nothing: the enum's values are its variants, and building the enum from a friend has no meaning.
- **There is no arithmetic-only capability**: `Math` brings `Bit`. `Rel` is the one comparison capability; `Ord` is not
  separable from `Eq` because `PartialOrd<Rhs>` requires `PartialEq<Rhs>`.
- **`Rel` friends are `Copy`.** `PartialEq`/`PartialOrd` take the right-hand side by reference and cannot call a
  consuming conversion, so a `Rel` friend is copied. The friend's `Copy` is asserted where it is declared
  (`assert_copy`), so one without it fails there even on a generic wrapper whose comparisons nothing uses; the
  comparison impls are bounded on `Copy` as well (ADR 0020), which keeps a friend without it to that one error.
- **The primitive compares on the left on request.** `W == P` is the `Rel` friend impl. With `with = primitive_left`
  (off by default; integral and float), typekin also emits `PartialEq<W> for P` and `PartialOrd<W> for P` under the same
  comparison flags and constness, so `len > cap` reads as written rather than reversed to `cap < len`. The orphan rule
  allows them because `W` is local. They are opt-in because an impl on a primitive is seen by every crate that links the
  wrapper's: beside `PartialEq<u8> for u8` it makes `byte == "5".parse().unwrap()` ambiguous (E0283) in a crate that
  never names the wrapper. The flag needs the primitive to hold `Rel` (by its overlay, or a declared friend); without it
  the flag is an error. Only the raw primitive gets them: another `Rel` friend may be a typekin wrapper whose own friend
  impls could overlap.
- **Per family**, a capability a site does not accept is an error at the capability. Integral targets and a bitflag's
  nested `integral = [..]` accept all six. Floats accept `Make`, `Math` (implying `Make` only), and `Rel`, and primitive
  `Rel`/`Math` friends must convert exactly (ADR 0004). The bitflag root accepts `Bit` only, implying nothing, for the
  enum-left operators (ADR 0028). Text accepts `Make` only, since it always compares with itself (ADR 0030).

### Built-in friends and same-type operations

- **Automatic raw friendship.** The wrapper's own primitive is a friend without being declared: an integer's holds
  `Math`, `Bit`, and `Rel` by default, a float's `Math` and `Rel`. Each overlay row says what it grants or has no say
  (`OverlaySpec::primitive`, ADR 0014): `int` and `wrapping` set `Math`, `Bit`, and `Rel`, `limit` sets `Rel`, the other
  restricted overlays (`sequential`, `circular`, `delta`, `point`, `nominal`, `counter`, `saturating`) set none, and
  `checked` and `step` have no say, so the layer below shows through. Layered in overlay order into `Cfg::primitive`,
  the last overlay with a say decides. A packed record's integral core sets it empty: its raw integer is no field value
  (`integral_cfg`, ADR 0029).
- **Raw `Make`.** An unvalidated wrapper's primitive also gets `Make`, and so does every other primitive that converts
  into it without loss (`can_safe_cast_to`, an `as` cast, gated by `cfg` where only some pointer widths allow it, ADR
  0003). A validated wrapper has no automatic `Make`; its raw entry point is `try_make` (ADR 0018).
- **A declared friend only adds.** `friend = _(u8) -> Math` gives a `sequential` or `saturating` type `+ u8` again.
  Nothing removes a built-in capability: a type that must not compare with its primitive uses a restricted overlay,
  which grants nothing, and declares what it wants.
- **The wrapper is its own friend** for `Make` (its `raw()` value) wherever `of` exists, and for `Rel`, unless its
  same-type `==` is a derived `PartialEq` (ADR 0019), whose impls a `Rel` friendship would overlap; a declared
  `_(Self) -> Rel` is then dropped.
- **Same-type operations come from `self_math`/`self_bit`**, not from friendship: declaring the wrapper as its own
  `Math` or `Bit` friend is an error ("self math operations use `self_math`, not `friend`"; `self_bit` likewise). Friend
  capabilities apply only to other operand types. A generic wrapper, which has no separate same-type impl (it would
  overlap the friend impl, ADR 0020), is internally its own `Math`/`Bit` friend under those flags.
- **The protocol declares what is used.** A capability trait is emitted exactly where something uses it
  (`protocol_trait_used`): a friend holding the capability (built-in friends included), an operator slot dispatching on
  its friends, or `of`/`try_of` for `Make`; so `Within` and `Rescale` traits exist where a friend holds them, and a
  `sequential` type without `Rel` friends has no `{Type}Rel`. The seal is declared where a capability trait or the
  wrapper's own friendship (`own_friendship`) needs it. Under `external` the facet crate declares every trait and the expansion
  selects the same capabilities by grants or concrete impls. No flag declares or removes a part of the protocol, and
  removing friendship as a whole is not a flag either (ADR 0022).

### `of` and `try_of`

- **`of<T: Make>(it: T) -> Self`** builds the target through the friend's `Make::make`, which panics on a value the
  target rejects. Under the `checked` overlay a function may not panic, so `of` takes only `Within` friends, whose
  `make` cannot fail, through a `Within` protocol trait declared only there (ADR 0008, ADR 0026).

- **`try_of<T: Make>(it: T) -> Result<Self, Rejection>` exists with and without `checked`**, beside `of`. A downstream
  crate converting friends whose values it cannot vouch for gets the rejection as a value without making the whole type
  `checked`, which would also turn every operator into a `Result`:

  ``` rust
  #[typekin::integral(domain = 0..=100, friend = typekin _(SampleValue) -> Make)]
  struct Percent(u8);

  let percent: Result<Percent, u8> = Percent::try_of(sample);
  ```

  The rejection is what the type's inherent `try_make` reports: the raw value or the `error = Name` enum (integral,
  float, bitflag value types); text's `()` or its `Name` (ADR 0007). `of` and `try_of` are `const` together
  (`Konsts::Of`, `Konsts::Conversion`, ADR 0010); `try_of` is `#[track_caller]` only where a friend's `try_make` can
  still panic (without `checked`, only in the storage's write test, ADR 0012). A function never changes its signature
  with `checked`: `try_of` is the same function on a checked type.

- **`Make` has `try_make`.** The shared protocol emitter owns it (`Construction::reporting`): under `checked`,
  `Reporting::Instead(_or_err)`, so `Make` has `try_make` alone; without it, `Reporting::Beside(path)`, a constructor
  from the relation to `Result<Target, Error>`, so `try_make` sits beside `make`. Each friend says what its `try_make`
  builds through (`TryMakeWith`): the target's reporting constructor, its own (a `typekin` friend's, so implied checks
  stay skipped, ADR 0025), or `Ok` of what `make` builds (a `Within` friend, whose `make` cannot fail). `Within` and
  `Rescale` traits never get `try_make`. Under `external` the two are separate facet traits, `facet::TryMake` and
  `facet::Make: facet::TryMake`, whose defaults validate through `try_construct`: friends implement `TryMake` alone under
  `checked`, both otherwise, and only a `typekin` friend overrides them.

- **Per family.** Integral (with every fixed-overlay entry point, float, and bitflag value types) builds `try_make`
  without `checked` through private helpers: `_try_make(Raw) -> Result<Self, Rejection>`, emitted only where a friend
  holds `Make`, and a `typekin` friend's `_typekin_try_{n}`; both are `const` as `_or_err` is. Text has its own
  `TextMake` trait with `make_text` and `try_make_text` (ADR 0030).

- **No flag for either.** `of` and `try_of` exist together on every type with `Make` friends, except a packed record's
  integral core, which has neither (`Cfg::without_of`, ADR 0029). Text has both as well.

- **Not affected:** standalone `friends` (its `of` calls the user's `of_parts`, which has no rejection), the bitflag
  root (no `Make`), `packed` (no friend constructors), `Rescale` (no `Make`), and the facet crate (`of`/`try_of` stay
  inherent; no facet trait mirrors them, ADR 0038).

### Standalone `friends`

`#[typekin::friends(...)]` generates the protocol for a type typekin does not otherwise generate, and its `of`:

``` rust
#[typekin::friends(
    relation = (u64, u8),
    friend = [
        Reader::parts(Reader) -> [Make, Inspector],
        writer_parts(Writer) -> [Make, Inspector],
        crate::folks::executor_parts(ExecXX) -> [],
    ],
    scope = things,
)]
pub struct Document { id: u64, access: u8 }

impl Document {
    fn of_parts(it: (u64, u8)) -> Self { Self { id: it.0, access: it.1 } }
}
```

- **Keys:** `relation = Type` (required), `value = Type` (what conversions return; the relation by default),
  `seal = Ident`, `conversion = Ident` (default `to_<snake(last segment of the relation)>`, or `convert`), `friend`, and
  `scope = self | _ | [vis] module`.
- **Capabilities are user names** (`Inspector`): typekin gives them no meaning beyond a trait the user's own code bounds
  on. Every friend also gets `Make`, since `of` takes every friend.
- **Each capability trait declares and implements its own conversion; `Seal` is an empty marker.** A source converts one
  way: it may be listed more than once only with the same conversion and disjoint capability sets, which merge into one
  friend. Every declaration grants `Make`, so a second conversion would compete with the first for it ("a source
  declared again must name the same conversion"); an overlap is an error ("friend capabilities overlap for a source
  type"); both are reported at the later declaration. Every friend needs an explicit conversion ("concrete friendship
  requires `conversion(Type) -> Capabilities`"); `typekin` and `via` are rejected at parse.
- **`of<T: Make + Seal>(it: T) -> Self`** calls `Self::of_parts(<T as Make>::conversion(it))`: the user writes
  `of_parts`, typekin never constructs the item. The relation implements `Seal` and `Make`, so the relation converts
  without any friend: as itself, or with `Into` when `value` names another type (rustc reports a missing `From` at
  `value`).
- **Scope is explicit.** `_` (the default) wraps the protocol in `const _: () = { .. };`, `self` emits it beside the
  item, and a module name emits it into that module, which sees the item's module through `use super::*`; written
  `self::`/`super::` paths gain one level, and `of`'s visibility is re-anchored one level deeper, never widened
  (`inner_visibility`, as hiding does, ADR 0013). The protocol's declarations and impls always share one scope. Beside
  the item, the default `Seal` and `Make` carry the item's name (`DocumentSeal`, `DocumentMake`), so two `scope = self`
  protocols share a module.

### Emitters

- **Three emitters stay separate:** the shared `emit_protocol` (integral, float, bitflag), standalone `friends`
  (`emit_friendship`), and text (`make_friendship`). `emit_protocol` puts the conversion on the seal; standalone
  `friends` puts it on each capability. "A single configurable emitter would create a mode matrix over observable
  expanded code. That is more fragile than the duplication it would remove." Under `external`, `emit_protocol` and text's
  emitter implement the facet crate's traits (text's `TextMake` becomes `facet::TryMake` and `facet::Make`); standalone `friends`
  has no facet.
- The protocol's constness follows `konst = nightly` (`konst_friendship`, ADR 0010).
- `emit_protocol`'s `Make` trait provides `make` and `try_make` (`where Self: Sized`): `self` through the seal, then
  `_or_panic` and the reporting constructor (`_try_make` or `_or_err`), where some friend constructs so. That friend's
  impl is `impl __Make for u8 {}`; a `Within` or `typekin` friend (its own constructor) and a range-tested one
  (`Narrow`) write their methods. Under `external` the facet crate's provided methods play that part (ADR 0038).

## Evidence

- **Provided `Make` methods.** `xscript/shared_bench/bench.py --shape make --runs 5`: 100 `u32` wrappers with
  `domain = 1..=1000` and five primitive `Make` friends (`u8`, `u16`, `i8`, `i16`, `i32`); method as in ADR 0001's
  Evidence (rustc 1.102.0-nightly cb1dc3302 2026-12-11, x86_64-unknown-linux-gnu, consumer `cargo check` in the dev
  overlay, least and median of 5 alternated runs, `#[typekin::integral]` expansion from `-Zmacro-stats`). Before
  (`0ed1fc3`) 2.31 s / 2.35 s, 264,720 lines, 12,092,150 bytes; after (`799291e`) 2.30 s / 2.34 s, 261,520 lines,
  11,971,190 bytes: 1% of the expansion, the check time within noise. Against base `3a7f03d` in a second run, the final
  tree (`4622236`) checks in 2.28 s / 2.29 s against 2.29 s / 2.31 s, 11,983,790 against 12,081,350 bytes.
- **`extra_caps` removed** (2026-12-12). `xscript/phase8_bench/bench.py --runs 5 --shape friends --shape friends_caps`;
  method, toolchain, and trees as in ADR 0022's Evidence. 100 standalone `friends` declarations with one
  `-> [Make, Bit]` friend expand to 3,700 lines and 93,520 bytes and check in 0.06 s (least) at `cf7f0a0`, `0720b2a`,
  and the working tree of 2026-12-13 alike. At `cf7f0a0`, `extra_caps = [Extra]` added one capability trait per
  declaration, 500 lines and 11,300 bytes over the 100, and no measurable time; it is now an unknown attribute. The
  removal has no compile-time effect on a declaration that did not use the key.

## Rejected alternatives

- **Marker-trait-only `#[friendship(friends = [..])] pub trait Marker {}`.** It generated nothing useful ("Currently
  friendship macro does nothing"); the construction machinery and the seal impls belong in the protocol.
- **Friendship as `From`/`Into`.** One global edge per pair cannot express that one source feeds different targets
  differently, and `From` "does not model these permissions" (PHILOSOPHY.md).
- **Generated `From<Friend> for Target` (`with = [from]`).** Accepted at first, then dropped. No direct edge is needed:
  each friend produces the relation in its own way. `From` also brings the blanket `TryFrom<Error = Infallible>`, which
  blocks a real fallible `TryFrom` for that pair.
- **A fallible friendship conversion.** "My goal was to force developers to use Friendship for infallible"; a fallible
  conversion would be a second conversion model. `try_of` is not one: the conversion stays infallible, and only the
  target's validation of the converted value is reported.
- **`try_of` only on checked types.** Implemented first: `try_of` and the friend `Make::try_make` replaced `of` under
  `checked`, and existed nowhere else. A crate that cannot vouch for a friend's values then had to make the whole type
  checked and lose its plain operators.
- **A `try_make` that unwraps into `make`.** Rewriting `make` on top of a reporting constructor would change `make`'s
  code without `checked` and the erasure the assembly tests check (ADR 0040).
- **Calling the public `try_make` from integral friends.** It is a public function, and generated code does not call
  public functions a user may take away.
- **A flag removing `of` and `try_of` (`fn_conv_of`), or one for `try_of` alone.** An overlay and the trait and group
  flags decide the API's shape, not one flag per item (ADR 0022).
- **Borrowed conversion with `&T`/`&mut T` forwarding.** The original protocol. Text friends produce a non-`Copy`
  `String`; friendship "consumes. This pushes allocation outside of this crate's level".
- **Friendship levels `Full`/`None`/`MathRel`/`XCustom(..)`, full access by default.** Replaced by an explicit
  capability list; no reason was recorded. `Math ⇒ Make + Bit` keeps one narrow bundle.
- **A `Numeric` alias (`Math + Bit + Relation + Make`) and a `Relation` capability.** `Relation` "grants no observable
  integral behavior"; both folded into `Math` and `Rel`.
- **`Rel` implying `Make`.** Comparing is not producing.
- **The `unsafe` capability (blind trust).** Implemented and removed (ADR 0025): construction through it skipped
  validation on the friend author's word. A variant in which "`unsafe` alone does not grant `Make`" was reversed in
  `d1640cd`; no reason was recorded.
- **Text `Math` (`Add<ValidatedText>`).** Concatenation is not an implied relation; mutation goes through `map` (ADR
  0030).
- **Other syntaxes.** `Type(conv = f, cap = [..], trusted = ..)`, `Source: Inspect + Trust => conv`,
  `Source: [..] => conv`, `Source => conv with [..]`, `Source { conv:, cap: }`. The user chose the fn-like form: "I want
  this: `inspector_text(InspectorSource) -> [Inspect, Trust]`, as if defining an fn." Old syntax is a hard error with no
  aliases or migration diagnostics ("Just make the breaking changes"); the `conv`/`cap` grammar stays gone.
- **`conv = self` on primitive friends.** Replaced by automatic raw friendship; no reason was recorded.
- **`Self(T)` as the implicit spelling.** Rejected with a diagnostic pointing to `_(T)`; no reason was recorded.
- **Capability-only `_ -> Caps` markers.** Added to replace a dummy `conv = x`, then removed (`5d21fb1`): there is no
  standalone marker declaration. Typed `_(T)` was removed in `5d21fb1` in favour of `self(Prim)` and restored in
  `3beaaef`; no reason was recorded for either change.
- **One conversion on `Seal` for standalone `friends`.** "each trait extending Seal must do it on its own": each
  capability trait declares its conversion.
- **A conversion per capability for one source (`[a(Src) -> Make, b(Src) -> Bit]`).** Every declaration also grants
  `Make`, so merging let the later conversion replace the earlier one for `Make` and `of`, and `[a(Src), b(Src)]` left
  `a` unused. A source now converts one way.
- **Making the literal `of(123)` work by renaming the generic `of` to `of_friend`.** An API cutover.
  **Befriending `i32`** for it was rejected too ("`i32 → u32` is not a safe cast"); unvalidated types have `make(raw)`
  instead (ADR 0018).
- **Self-friendship for `Foo + Foo`.** "The same concept of friendship is reused… This needs to change": same-type
  operations have their own flags.
- **An inverse-relation `Project` capability.** The destination already declares the reverse edge
  (`header_to_id(PageHeader) -> Make`), so `Project` "would only rename `Make`".
- **A one-to-many split capability.** Each destination declares its own `Make`; one macro constructing several types
  would couple their ingress.
- **Generated reverse operators (`u32 + Wrapper`).** Coherence forbids them where `Add` and `u32` are both foreign; for
  two local wrappers an automatic reverse "would pick the wrong owner and the wrong meaning". Reverse comparisons are
  generated only for the raw primitive (above).
- **Reverse comparisons for every `Rel` friend.** A friend that is itself a typekin wrapper has its own `PartialEq<T>`
  impls, which could overlap.
- **Flags for the built-in friendship and the protocol.** `self_friend_make`, `self_friend_math_ops`,
  `self_friend_math_bit`, and `self_friend_rel` granted the primitive its capabilities, and the overlays used them as
  presets; `friend_seal`, `friendzone_seal`, and `friendzone_friend_{make,math_ops,math_bit,rel}` declared the parts of
  the protocol. They configured plumbing, not API: a protocol part could be turned off only while nothing used it
  (turned off while used, rustc failed inside the expansion), so those flags could remove only what was unused anyway.
  The overlay rows decide the primitive's capabilities, and the protocol declares what is used.
- **A declared primitive replaces the default** (`_(u8) -> []` for none). It would keep an escape from the reversed
  comparisons, at the price of `friend` meaning "add" for every type but one.
- **`#[typekin::constructor]`, a separate attribute composed with `friendship`.** It took `relationship = PATH`,
  `maker = Ident`, and `friend = ..`, always added `Make`, and needed a `Copy` relation; the first typekin attribute on
  an item handled and stripped both. It stayed `#[doc(hidden)]`, "experimental and unfinished", with no consumer, and is
  removed with its paired parsing. `friends` keeps what it used from it: `scope` and the generated `of`.
- **Merging the constructor into the friendship attribute** (`friendship(constructor = ...)`). Proposed because a
  separate attribute cannot reach another macro's anonymous-`const` traits; the user rejected merging macros: the first
  macro handed the tokens should handle every typekin attribute and strip them.
- **A forwarding attribute plus a public `typekin::__constructor` macro.** Generated attributes expand in the consumer
  crate, so the macro had to be publicly exported; `#[doc(hidden)]` hides it from docs but does not make it private, an
  unacceptable `__` pseudo-API. It also relied on generated attributes that `expandem` did not yet expand recursively.
- **A private generated protocol module** (`__typekin_document_friendship`) the constructor could name. It hides only
  the trait names: `impl Make for Reader {}` is globally coherent and takes part in trait resolution wherever it is
  written, so the module does not contain the protocol's behaviour.
- **An implicit `Self::` prefix on the relation path.** Reverted: "accept a path, including Self::foo... don't assume
  foo is on Self".
- **One configurable protocol emitter.** See Emitters.

## Consequences

- Non-`Copy` friends work and allocation stays with the caller. A friend is spent when it is used, and cross-type `Rel`
  exists only for `Copy` friends.
- An untrusted friend producing an invalid value panics in `of`; the contract has to be documented. `try_of` gives the
  rejection as a value with and without `checked`, so every type with a `Make` friend has `try_of`, and its `Make` trait
  `try_make`.
- `Percent == u8` is part of every `int` type, `u8 == Percent` only of one with `with = primitive_left`; a type that
  must not compare with its primitive uses a restricted overlay and declares the friends it wants.
- A type whose friends and operators never use a capability carries no public trait for it, and under `external` no impl of
  the facet crate's.
- The integral/bitflag/float protocol, standalone `friends`, and text differ in where the conversion lives; a change to
  one has to be checked against the others.
- Several syntax reversals have no recorded reason (`_(T)`, `Self(T)`); do not re-open them without new evidence.
- No proc-macro forwarding protocol is exposed. The forwarding experiment left `expandem` able to expand attributes
  produced by an earlier expansion, with `--max-expansion-depth` (default 128) against self-reproducing macros; typekin
  does not depend on it.
