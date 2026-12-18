# ADR 0014: Integral overlays

- Status: Accepted (partly implemented: the facet crate aspects of ADR 0038 are not); the 2026-12-17 revisions (the `external`
  flag on by default; overlays, which renamed profiles and gave them layer semantics): Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-17: the `external` flag on by default, ADR 0041; 2026-12-17: profiles renamed
  overlays, each overlay a layer with a say per setting)
- Related: `typekin-macros/src/integral/overlay.rs` (`Arithmetic`, `OverlaySpec`, `OverlaySpec::primitive`,
  `OverlaySpec::checked`, `OVERLAYS`, `OverlayKind`, `Overlay`, `Overlay::checks`, `Overlays`, `Overlays::step_span`,
  `Overlays::turning_on`), `typekin-macros/src/integral/flags.rs` (the flag groups `RESTRICTED_OPERATORS`,
  `SATURATING_OFF`, `UNSATURATED`, `ORDERING`, `ADDITIVE_MATH`, `FALLIBLE_CONVERSIONS`, `POINT_OFF`, `NOMINAL_OFF`,
  `COUNTER`, `CLAMPED`; the `IntegralFlag` rows), `typekin-macros/src/integral/cfg.rs` (`Cfg::parse_kind_with_overlay`,
  `Cfg::resolve`, `resolve_layers`, `settle_flags`, `settle_step`, `Cfg::primitive`),
  `typekin-macros/src/zmachinery/zz_flags.rs` (`FlagRow`, the overlay-only flags), `typekin-macros/src/lib.rs` (the
  fixed-overlay entry points, `overlaid_integral`, `overlay_kind`), `typekin-macros/src/zmachinery/zz_lib.rs`
  (`Site::FixedOverlay`), `typekin-macros/src/integral/items.rs` (`make_first`, `first_error`, `make_counter`),
  `typekin-macros/src/integral/impls.rs` (`Maker::plan_step`), `typekin-macros/src/bitflag.rs` (`parse_integral`),
  `typekin-macros/examples/my_counter.rs`, `typekin-macros/examples/my_limit.rs`,
  `typekin-macros/examples/my_nominal.rs`, `typekin-macros/examples/my_f32_point.rs`; ADR 0005, ADR 0006, ADR 0008, ADR
  0009, ADR 0010, ADR 0012, ADR 0015, ADR 0016, ADR 0018, ADR 0019, ADR 0020, ADR 0021, ADR 0022, ADR 0023, ADR 0024,
  ADR 0026, ADR 0027, ADR 0038, ADR 0041

## Context

Integral wrappers need behaviors beyond "integer-like with primitive operators": wrapping, checked, serial-number and
affine-point semantics, identifiers that are only told apart, counters that only step, bounds that are only compared,
quantities that saturate, failures reported as values, and stepping through a range. These must compose with the
`with`/`without` flags without a second configuration system.

Until the 2026-12-17 revision these were profiles: presets that applied `preset_off`, then `preset_on`, and that could
only turn operators off, so a later profile never brought back what an earlier one removed. The revision, not yet
implemented, renames them overlays and makes each one a layer.

## Decision

### Overlays are layers over typekin's defaults

- Like a layered filesystem: the base is typekin's defaults, and each overlay in `overlay = [a, b]` applies a layer in
  order. For each setting an overlay either **has a say** (sets it on, sets it off, or sets a value) or **has no say**,
  and the layer below shows through. What the top-most layer with a say decides is the result.
- `overlay = NAME { with = …, without = … }`: the body is part of the overlay's own layer, on top of its settings; it is
  optional and takes only `with` and `without` (any other key is the generic unknown attribute). The root
  `with`/`without` is the top layer, so it always wins, regardless of order.
- **Which items exist is the overlays' alone.** The operator flags (`math_add` … `math_xor`, `math_not`, `math_neg`),
  `map`, the counter API, the clamping constructors, and `range` are overlay-only flags, which `with`/`without` cannot
  name (an unknown flag); only overlays have a say about them. An overlay with a say about an operator can bring it back
  after an earlier one removed it: `[point, circular]` is plain `circular`. `with`/`without` name the trait and group
  flags (`ord`, `into`, `try_into`, `as_ref`, `core_bits`, `assign`, `self_math`, …; ADR 0022), which an overlay may set
  and the caller may set again.
- **Conflicts are checked on the resolved result**, not per layer, and reported at the overlay (or root flag) that set
  the later of the two: a counter API beside circular arithmetic, linear ordering on a circular type, `step` on a
  circular type.
- The arithmetic, circularity, and `precedes` come from the top-most overlay with a say about arithmetic
  (`Overlays::arithmetic`, `Overlays::effective`); `point`, `nominal`, `limit`, `checked`, and `step` have none, so they
  layer on top: `[circular, point]` stays primitive-wrapping, and `[circular, nominal]` keeps `precedes` and no linear
  order.
- **Arithmetic is an aspect an overlay selects, not an overlay.** The selected `Arithmetic` (`Primitive`,
  `PrimitiveWrapping`, `Checked`, `Saturating`) and the `checked` modifier's failure handling are what the operators
  compute with; under `with = external` they are the wrapper's facet aspects (`Arith`, `Level`; ADR 0038), one facet type
  per arithmetic and per level. `saturating` the overlay selects `Saturating` the arithmetic, and `sequential` and
  `counter` both select `Checked`; no facet item names an overlay's operators. Revised 2026-12-17, not yet
  implemented: `external` is on by default (ADR 0041), so every overlay's operators go through these aspects unless the type
  says `without = external`; overlays still choose no mode.
- No overlay given is not `int`: `Overlays` is a `Vec<Overlay>` and `is_default()` means the list is empty. Without an
  overlay the arithmetic is `Primitive` and only typekin's defaults apply. Bitflag's nested `integral = [..]` checks
  `is_default()` and rejects any overlay (`bitflag integral configuration only supports the default overlay`). An
  overlay listed twice is an error at the second (`duplicated overlay`).
- Overlays say how a type's values compute and which operations it has. Two are modifiers, `checked` and `step` (below):
  each has a say about one thing only and stands in a list beside the other overlays, in either order. Outside
  `checked`, rustc's own checks stay rustc's (ADR 0009); `sequential`'s and `counter`'s overflow check is typekin's and
  runs in every build, as validation does.
- **The primitive's built-in capabilities** are a setting like any other. An integer wrapper's own primitive starts with
  `Math`, `Bit`, and `Rel` (a float's with `Math` and `Rel`); each overlay with a say sets them, and the result is
  `Cfg::primitive`, which the friendship protocol reads (ADR 0024). A declared friend only adds:
  `friend = _(u8) -> Math` gives a `sequential` type `+ u8` again.

### Data model

One `OverlaySpec` row per `OverlayKind` in `OVERLAYS`, at the kind's index (a `const` assertion checks the order). Each
column is a say: on, off, a value, or none (the layer below shows through); flag columns cover the groups below. Beside
them, whether a float field accepts the overlay and whether it reports every failure (`checked`). An `Overlay` is its
kind plus the `FlagSettings` of its body and the span where it is named. A new fact about overlays is a new column, not
a `match` on the kind spread over the parser and the checks.

The says (— is no say):

| Overlay | Arithmetic | Circular, `precedes` | `+`, `-`, `Neg` | `*`, `/`, `%`, bitwise, shifts | `core_*`, `self_bit`, `bit_access` | `ord`, `partial_ord` | fallible conversions | radix fmt, `as_ref`, `from_str`, `into`, `map`, clamping | counter API | primitive keeps |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `int` | `Primitive` | linear | on | on | on | on | — | — | — | `Math`, `Bit`, `Rel` |
| `wrapping` | `PrimitiveWrapping` | linear | on | on | on | on | — | — | — | `Math`, `Bit`, `Rel` |
| `sequential` | `Checked` | linear | on | off | off | on | — | — | — | nothing |
| `saturating` | `Saturating` | linear | on | `*`, `/` on; `%`, bitwise, shifts off | off | on | — | — | — | nothing |
| `circular` | `PrimitiveWrapping` | circular, `precedes` | on | off | off | off | — | — | — | nothing |
| `delta` | `PrimitiveWrapping` | circular, no `precedes` | on | off | off | off | — | — | — | nothing |
| `point` | — | — | `+`, `Neg` off (`-` —) | off | off, and the float surface off | — | — | — | — | nothing |
| `counter` | `Checked` | linear | off | off | off | on | — | — | on | nothing |
| `limit` | — | — | off | off | off | — | off | — | — | `Rel` |
| `nominal` | — | — | off | off | off | off | off | off | off | nothing |
| `checked` | failure level: reports; no other say | | | | | | | | | |
| `step` | `Step` on; no other say | | | | | | | | | |

Compositions: `[circular, point]` is wrapping and circular with `-` only; `[point, circular]` is `circular` (its say
overrides point's removals); `[counter, sequential]` is `sequential` with the counter API; `[nominal, int]` has `int`'s
operators and ordering, while nominal's removals of conversions and formatting stay (`int` has no say about them).

The groups; the operator, `map`, counter, and clamping flags among them are overlay-only:

- `RESTRICTED_OPERATORS`: `*`, `/`, `%`, and the bitwise operators and shifts (`math_mul`, `math_div`, `math_rem`,
  `math_and`, `math_or`, `math_xor`, `math_not`, `math_shl`, `math_shr`); their assignments follow them (ADR 0020).
- `SATURATING_OFF`: `self_bit`, `bit_access`, and every integer `core_*` group (`core_bits`, `core_bytes`, `core_math`,
  `core_wrapping`, `core_saturating`, `core_overflowing`, `core_strict`).
- `ORDERING`: `ord`, `partial_ord`. `FALLIBLE_CONVERSIONS`: `try_into` (`TryFrom` and every `try_into_*`).
- `ADDITIVE_MATH`: `math_add`, `math_sub`, `math_neg`.
- `POINT_OFF`: `math_add`, `math_neg`, and the float surface a point does not have (`core_float`, `float_math`, `sum`,
  `product`).
- `NOMINAL_OFF`: radix formatting, `as_ref`, `from_str`, `into` (`From` and every `into_*`), `map`, the counter API, and
  the clamping constructors.
- `UNSATURATED`: `%` and the bitwise operators (ADR 0016).
- `COUNTER`: `first`, `fn_next`, `fn_saturating_next`, `fn_checked_next`.
- `CLAMPED`: `fn_make_clamped`, `fn_from_f64_clamped` (ADR 0027), on by default and dropped where the domain is not one
  interval or the type is circular.

### The overlays

- **`int`**: primitive operators; the full default surface of operators and ordering.

- **`circular`** and **`delta`**: `+`, `-`, and `Neg` wrap (`wrapping_*` on primitive storage); no linear order. A
  resolved circular type rejects `ord`/`partial_ord` (`circular overlays do not support linear ordering`), clears the
  clamping constructors (no linear order to clamp into; ADR 0027), rejects a counter API
  (`overlay = [counter, circular]`: no linear order to step through), and rejects the `step` overlay (`Step`'s successor
  laws cannot hold across wraparound; ADR 0019). They keep their conversions (`into_*`, `Into`, `try_into_*`): a
  conversion yields the value's representation, a sequence number's wire integer, not an order. `circular` always has
  `precedes`, `delta` never (ADR 0015).

- **`sequential`**: `+`, `-`, and `Neg` with checked arithmetic, failing with typekin's `Overflow` message, or reporting
  no result under `checked`.

- **`wrapping`**: `+`, `-`, `Neg` and the other operators wrap with the primitive's `wrapping_*` (`PrimitiveWrapping`),
  as `circular` and `delta` do; linear order and the ordinary API stay, and the value is stored as under any overlay
  (ADR 0012; its `Wrapping<P>` storage was removed on 2026-12-12).

- **`point`**: a position, with no arithmetic of its own: no point + point, point − point allowed (ADR 0015). On an
  `f32`/`f64` field it is a float point and also drops `Neg`, `Sum`, `Product`, and the `core_float`/`float_math`
  methods.

- **`nominal`**: a value that is only told apart from others (an identifier, a port, a header field). It keeps
  construction, `raw()`, `Eq`, `Hash`, `Debug`, `Copy`, `Clone`, and the `Within` source items every integer publishes
  (ADR 0026), and drops every operator, linear ordering, every conversion, radix formatting, `AsRef`, `FromStr`, `map`,
  comparison with the primitive, `core_*`, the counter API, and the clamping constructors. `with` turns the trait and
  group flags among them on again (`ord`, `into`, `fmt_hex_lower`, `from_str`, …), and a friend declaration of the
  primitive (`_(u16) -> Rel`) brings back the comparison; operators, `map`, the counter API, and the clamping
  constructors come back only through a later overlay with a say about them.

  ``` rust
  #[typekin::nominal(with = display)]
  struct Port(u16);

  const HTTP: Port = Port::make(80);
  let http = Port::make(80);
  assert_eq!(http, HTTP);
  assert_eq!(http.raw(), 80);
  // Rejected by the types: `http + 1`, `http < http`, `http == 80u16`, `http.into_u32()`.
  ```

- **`counter`**: `sequential` without `+`, `-`, and `Neg`: a value that only steps by one (a revision, a generation). It
  turns on the counter API below.

- **`limit`**: no operators, `Neg`, `core_*`, or fallible conversions: a bound other values are checked against (a
  capacity, a retry budget), so no `limit * 2` can leave the domain at run time. It has no say about ordering, so alone
  it keeps linear ordering, the lossless conversions (ADR 0018), and comparison with its primitive on the right: its
  primitive column keeps `Rel` (`with = primitive_left` adds the primitive on the left, ADR 0024). `with = try_into`
  restores the fallible conversions.

  ``` rust
  #[typekin::limit(domain = 1..=65535)]
  struct PayloadLimit(usize);

  let limit = PayloadLimit::try_make(1024).unwrap();
  assert!(limit < 2048usize);
  assert_eq!(limit.into_u64(), 1024);
  ```

- **`saturating`**: `+`, `-`, `*`, `/`, and `Neg` stop at the accepted domain's bounds (ADR 0016).

### Modifier overlays

- **`checked`** reports every failure instead of panicking. Its row has a say about the failure level only
  (`OverlaySpec::checked`), and `Cfg::resolve` sets the internal `PanicAt::Nothing` when any listed overlay is `checked`
  (`Overlay::checks`); what that does to operators, forms, and proofs is ADR 0008. `[sequential, checked]` and
  `[checked, sequential]` are the same type, and floats accept it beside `int` and `point`.
- **`step`** implements the nightly `core::iter::Step` (ADR 0019), and nothing else does: `range` is an overlay-only
  flag that only `Cfg::settle_step` turns on. It is an error at its name (`Overlays::step_span`) without
  `with = nightly` (ADR 0010: `` the `step` overlay implements the nightly `Step`; add `with = nightly` ``), on a
  resolved circular type, on a float, and where the type's step could fail under `checked`, which `Step::forward` cannot
  return: `Checked` and `Primitive` arithmetic always, wrapping arithmetic beside validation, `saturating` never. Beside
  `valid` callbacks it is an error at the first callback, and where the accepted domain is not one interval at every
  pointer width an error at the domain (`Maker::plan_step`).
- Bitflag's `integral = [..]` takes no overlay, so it has neither.

### The counter API

- Four overlay-only flags, `first`, `fn_next`, `fn_saturating_next`, and `fn_checked_next`, off by default. `counter`
  turns them on, also in a list beside other overlays (`overlay = [counter, limit]`); a resolved circular type with them
  is an error at whichever of the two overlays came later (`Overlays::turning_on`), and `nominal` after `counter` turns
  them off.
- `FIRST` is the least value of the validation's `Within` form (ADR 0026) at each pointer width, of the accepted domain
  where `refine` is given (ADR 0006), built without validation; it shares its emitter with `MIN` (ADR 0023). A
  validation without a form fails at the first callback, else the domain:
  `` `counter` needs the lowest valid value (`FIRST`) at expansion time, but … ``.
- `next(self)` is `self + 1` with checked arithmetic whatever the overlays', validated, and fails as an operator does: a
  panic by default, `Result<Self, Option<Raw>>` under `checked`. It skips validation only when the domain is one
  interval up to the type's maximum at every width (`successor_closed`, ADR 0005). `saturating_next` returns `self`
  where `next` fails; `checked_next` returns `None` there (ADR 0021). Neither panics on a failure nor changes its
  signature with `checked`.
- All three are `const` by the `Value` constness group (ADR 0010), which makes the validating helpers `const` too. Under
  `with = external` the facet crate's `Counter` trait provides them where it can express them (ADR 0038). Revised 2026-12-17, not
  yet implemented: with `external` on by default, the default mode keeps the three inline wherever `konst = stable` makes them
  `const`, and only the nightly mode (`konst = nightly`) moves them to `Counter` (ADR 0041).

``` rust
#[typekin::counter(domain = 1..)]
struct Revision(u64);

let first = Revision::FIRST;
let last = Revision::try_make(u64::MAX).unwrap();
assert_eq!(first.raw(), 1);
assert!(first < first.next());
assert_eq!(last.saturating_next(), last);
assert_eq!(last.checked_next(), None);
```

### Entry points

- Each overlay but `int` and the modifiers has a fixed-overlay entry point:
  `#[typekin::{circular, delta, sequential, wrapping, point, nominal, counter, limit, saturating}(...)]` ≡
  `#[typekin::integral(overlay = NAME, ...)]`. Their arguments are `integral`'s, parsed at `Site::FixedOverlay`, which
  rejects `overlay` (`overlay is selected by this macro`); overlay settings go directly in the arguments. Lists of
  overlays need `integral`, so a checked or stepping counter is `#[typekin::integral(overlay = [counter, checked])]` or
  `#[typekin::integral(overlay = [counter, step], with = nightly)]`.
- `point` reads its field before parsing: an `f32`/`f64` field expands as `float(overlay = point, ...)`. The other entry
  points reject a float field (`the circular overlay requires an integer value field`), and `float` accepts only `int`,
  `point`, and `checked` (`float types support only the int, point, and checked overlays`).
- `produce` and the overlays' arithmetic apply to every right-hand side of an operator (ADR 0020).

## Rejected alternatives

- **`ProfileConfig` + `IntProfile` split.** The user: it does "not make sense. Each IntProfile instance must be a struct
  instance with the fields it needs."
- **One enum with a struct per profile** (`enum Profile { Int(Int), Circular(Circular), … }`). Implemented first and
  replaced by the `PROFILES` table (now `OVERLAYS`): five of the structs held nothing but `settings`, and the facts were
  spread over `arithmetic()`, `preset_off()`, `from_name`, and the float checks. What the structs were for stays: a key
  an overlay does not take is the generic unknown attribute.
- **A special-case error for keys from other profiles.** The user: each profile "must give the feel that each enum
  instance has its own unique parser unaware of others."
- **Making resolved `int` report `is_default()`, or a separate `enum Default { Integral }` tag.** "The whole point … was
  that `default != integral`. You can't cheat by having them equate." Default means different things for bitflag and
  text.
- **Parse a list, select one profile.** "Do not model `profile` internally as one enum selected from a list; model it as
  an ordered sequence of profile applications."
- **Last profile wins wholesale.** `[circular, point]` would revert to primitive arithmetic; each layer decides only
  what it has a say about instead.
- **Required `{}` bodies.** Dropped as noise.
- **Circular profiles dropping their linear conversions** (`into_*`, `Into`, `try_into_*`), as they drop ordering. A
  conversion yields the representation, not an order, and `raw()` stays either way, so dropping them would remove
  convenience without preventing linear use.
- **`#[typekin::int]`.** Implemented first and removed (`42b03b9`): `int` has no entry point of its own beyond the
  default arithmetic, so `#[typekin::integral]` already is that entry point.
- **Operators, `map`, the counter API, and the clamping constructors as user flags** (`with = math_xor`,
  `without = math_add`, `with = fn_next` on `int`, `without = first`). A caller could bring back what an overlay removed
  (a circular type with bitwise operators, `+ 1` on a counter), so each overlay needed denials guarding the explicit
  requests (`saturating`'s `%`, circular counters and clamping, unsigned `Neg`). The owner chose overlays as the only
  source; listing `counter` brings the counter API to another linear overlay.
- **Group flags `arith`, `bitwise`, `neg`, or one `next` flag for the counter API.** They would re-enable operators or
  steps an overlay removed, for the same reason.
- **Presets over the primitive's friendship flags** (`self_friend_rel`, `self_friend_math_ops`, `self_friend_math_bit`;
  the restricted profiles cleared them and `limit` set `Rel` again). They configured protocol plumbing rather than API;
  the primitive column states the same per overlay, and a declared friend adds what a type wants (ADR 0024).
- **Fixed-overlay entry points for the modifiers** (`#[typekin::checked]`). Every other overlay would then need a
  checked or stepping twin; `integral(overlay = [..])` composes them.
- **`Step` by flag** (`with = range`, or implied by `with = nightly` wherever a type can step). A type that could not
  step got none silently, and every nightly type gained a `Step` impl whose feature gate its crate then needed. Asked
  for by name, a type that cannot step fails at expansion rather than where a range is iterated.
- **Presets that only turn operators off, so a later profile never brings back what an earlier removed** (`preset_off`,
  then `preset_on`, with the arithmetic from the last profile carrying one). The model until 2026-12-17, superseded: the
  user chose layer semantics, where an overlay with a say decides, whatever came before, and conflicts are checked once
  on the result.
- **The name "profile".** It suggested picking one; layers compose, and "overlay" says so.

## Consequences

- Fixed-overlay entry points cannot layer; `integral(overlay = [..])` can.
- An overlay's trait and group flags can be set again with `with`/`without`, except linear ordering on a resolved
  circular type; operators, `map`, the counter API, the clamping constructors, and `Step` follow the overlay list alone,
  so an operator set is chosen by overlays (`overlay = [circular, point]` rather than `circular` without `+`; ADR 0015).
- The order of a list matters wherever two overlays have a say about the same setting: `[circular, point]` and
  `[point, circular]` are different types.
- Mixed right-hand types with outputs of their own are hand-written impls (ADR 0020); an overlay never varies per
  right-hand side.
