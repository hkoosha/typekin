# ADR 0014: Integral profiles

- Status: Accepted (partly implemented: the runtime aspects of ADR 0038 are not)
- Date: 2026-11-04 (revised 2026-12-12)
- Related: `typekin-macros/src/integral/profile.rs` (`Arithmetic`, `ProfileSpec`, `ProfileSpec::primitive`,
  `ProfileSpec::checked`, `PROFILES`, `ProfileKind`, `Profile`, `Profile::checks`, `Profiles`, `Profiles::step_span`,
  `Profiles::turning_on`), `typekin-macros/src/integral/flags.rs` (the flag groups `RESTRICTED_OPERATORS`,
  `SATURATING_OFF`, `UNSATURATED`, `ORDERING`, `ADDITIVE_MATH`, `FALLIBLE_CONVERSIONS`, `POINT_OFF`, `NOMINAL_OFF`,
  `COUNTER`, `CLAMPED`; the `IntegralFlag` rows), `typekin-macros/src/integral/cfg.rs` (`Cfg::parse_kind_with_profile`,
  `Cfg::resolve`, `resolve_layers`, `settle_flags`, `settle_step`, `Cfg::primitive`),
  `typekin-macros/src/zmachinery/zz_flags.rs` (`FlagRow::preset_on`, `FlagRow::preset_off`), `typekin-macros/src/lib.rs`
  (the fixed-profile entry points, `profiled_integral`, `profile_kind`), `typekin-macros/src/zmachinery/zz_lib.rs`
  (`Site::FixedProfile`), `typekin-macros/src/integral/items.rs` (`make_first`, `first_error`, `make_counter`),
  `typekin-macros/src/integral/impls.rs` (`Maker::plan_step`), `typekin-macros/src/bitflag.rs` (`parse_integral`),
  `typekin-macros/examples/my_counter.rs`, `typekin-macros/examples/my_limit.rs`,
  `typekin-macros/examples/my_nominal.rs`, `typekin-macros/examples/my_f32_point.rs`; ADR 0005, ADR 0006, ADR 0008, ADR
  0009, ADR 0010, ADR 0012, ADR 0015, ADR 0016, ADR 0017, ADR 0018, ADR 0019, ADR 0020, ADR 0021, ADR 0022, ADR 0023,
  ADR 0024, ADR 0026, ADR 0027, ADR 0038

## Context

Integral wrappers need behaviors beyond "integer-like with primitive operators": wrapping, checked, serial-number and
affine-point semantics, identifiers that are only told apart, counters that only step, bounds that are only compared,
quantities that saturate, versions, failures reported as values, and stepping through a range. These must compose with
the `with`/`without` flags without a second configuration system.

## Decision

### Profiles are presets over flags

- `profile = NAME { with = …, without = … }` turns flags off and on; the body is optional and takes only `with` and
  `without` (any other key is the generic unknown attribute). Explicit root `with`/`without` always win, regardless of
  order.
- `profile = [a, b]` is an ordered sequence of applications: each profile applies its preset (`preset_off`, then
  `preset_on`), then its own body; the root settings apply last. A profile whose preset resets a flag drops the explicit
  settings of that flag made before it (`Profiles::explicit_flag`).
- **Which items exist is the profiles' alone.** The operator flags (`math_add` … `math_xor`, `math_not`, `math_neg`),
  `map`, the counter API, the clamping constructors, and `range` are preset flags: rows built with
  `FlagRow::preset_on`/`preset_off`, which `with`/`without` cannot name (an unknown flag). A profile in a list only
  turns presets on or off, so a later profile never brings back an operator an earlier one removed. `with`/`without`
  name the trait and group flags (`ord`, `into`, `try_into`, `as_ref`, `core_int`, `assign`, `self_math`, …; ADR 0022),
  which a preset may turn off and the caller may turn on again.
- The arithmetic comes from the last profile that carries one (`Profiles::arithmetic`); `point`, `nominal`, `limit`,
  `version`, `checked`, and `step` carry none, so they layer on top: `[circular, point]` stays primitive-wrapping, and
  `[circular, nominal]` keeps `precedes` and no linear order. That same profile (`Profiles::effective`) decides
  circularity, `precedes`, and `Wrapping` storage; a layer whose arithmetic a later one overrides decides nothing.
- **Arithmetic is an aspect a profile selects, not a profile.** The selected `Arithmetic` (`Primitive`,
  `PrimitiveWrapping`, `WrapperWrapping`, `Checked`, `Saturating`) and the `checked` modifier's failure handling are
  what the operators compute with; under `with = rt` they are the wrapper's runtime aspects (`Arith`, `Level`; ADR
  0038), one runtime type per arithmetic and per level. `saturating` the profile selects `Saturating` the arithmetic,
  and `sequential` and `counter` both select `Checked`; no runtime item names a profile's operators.
- No profile given is not `int`: `Profiles` is a `Vec<Profile>` and `is_default()` means the list is empty. Without a
  profile the arithmetic is `Primitive` and no preset applies. Bitflag's nested `integral = [..]` checks `is_default()`
  and rejects any profile (`bitflag integral configuration only supports the default profile`). A profile listed twice
  is an error at the second (`duplicated profile`).
- Profiles say how a type's values compute and which operations it has. Two are modifiers, `checked` and `step` (below):
  they select no arithmetic, preset nothing, and stand in a list beside the other profiles, in either order. Outside
  `checked`, rustc's own checks stay rustc's (ADR 0009); `sequential`'s and `counter`'s overflow check is typekin's and
  runs in every build, as validation does.
- **The primitive's built-in capabilities** come from the profiles too. An integer wrapper's own primitive starts with
  `Math`, `Bit`, and `Rel` (a float's with `Math` and `Rel`); each profile in order replaces them where its `primitive`
  column says, and `None` keeps the earlier grant. The result is `Cfg::primitive`, which the friendship protocol reads
  (ADR 0024). A declared friend only adds: `friend = _(u8) -> Math` gives a `sequential` type `+ u8` again.

### Data model

One `ProfileSpec` row per `ProfileKind` in `PROFILES`, at the kind's index (a `const` assertion checks the order): the
arithmetic (`Option<Arithmetic>`), the flag groups the preset turns off and on, the capabilities the own primitive keeps
(`primitive`), whether a float field accepts the profile, whether it selects `Wrapping` storage, whether it is circular,
whether it generates `precedes`, whether only its own macro selects it (`entry_only`), and whether it reports every
failure (`checked`). A `Profile` is its kind plus the `FlagSettings` of its body and the span where it is named. A new
fact about profiles is a new column, not a `match` on the kind spread over the parser and the checks.

+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| Profile      | Arithmetic          | Preset turns off                         | Preset turns on | Primitive keeps |
+==============+=====================+==========================================+=================+=================+
| `int`        | `Primitive`         | nothing                                  | nothing         | earlier grant   |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `sequential` | `Checked`           | `SATURATING_OFF`, `RESTRICTED_OPERATORS` | nothing         | nothing         |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `circular`   | `PrimitiveWrapping` | as `sequential`, `ORDERING`              | nothing         | nothing         |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `delta`      | `PrimitiveWrapping` | as `circular`                            | nothing         | nothing         |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `wrapping`   | `WrapperWrapping`   | nothing                                  | nothing         | earlier grant   |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `point`      | none                | as `sequential`, `POINT_OFF`             | nothing         | nothing         |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `counter`    | `Checked`           | as `sequential`, `ADDITIVE_MATH`         | `COUNTER`       | nothing         |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `limit`      | none                | as `counter`, `FALLIBLE_CONVERSIONS`     | nothing         | `Rel`           |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `nominal`    | none                | as `limit`, `ORDERING`, `NOMINAL_OFF`    | nothing         | nothing         |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `version`    | none                | as `nominal` without `ORDERING`          | nothing         | nothing         |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `saturating` | `Saturating`        | `UNSATURATED`, `SATURATING_OFF`          | nothing         | nothing         |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `checked`    | none                | nothing                                  | nothing         | earlier grant   |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+
| `step`       | none                | nothing                                  | nothing         | earlier grant   |
+--------------+---------------------+------------------------------------------+-----------------+-----------------+

The groups; the operator, `map`, counter, and clamping flags among them are preset flags:

- `RESTRICTED_OPERATORS`: `*`, `/`, `%`, and the bitwise operators and shifts (`math_mul`, `math_div`, `math_rem`,
  `math_and`, `math_or`, `math_xor`, `math_not`, `math_shl`, `math_shr`); their assignments follow them (ADR 0020). `+`,
  `-`, and `Neg` stay.
- `SATURATING_OFF`: what the restricted math turns off besides operators: `self_bit`, `bit_access`, and `core_int`.
  Every profile that turns it off also leaves the primitive no built-in capability but `limit`'s `Rel`.
- `ORDERING`: `ord`, `partial_ord`. `FALLIBLE_CONVERSIONS`: `try_into` (`TryInto` and every `try_into_*`).
- `ADDITIVE_MATH`: `math_add`, `math_sub`, `math_neg`.
- `POINT_OFF`: `math_add`, `math_neg`, and the float surface a point does not have (`core_float`, `float_math`, `sum`,
  `product`).
- `NOMINAL_OFF`: radix formatting, `as_ref`, `from_str`, `into` (`Into` and every `into_*`), `map`, the counter API, and
  the clamping constructors.
- `UNSATURATED`: `%` and the bitwise operators (ADR 0016).
- `COUNTER`: `first`, `fn_next`, `fn_saturating_next`, `fn_checked_next`.
- `CLAMPED`: `fn_make_clamped`, `fn_from_f64_clamped` (ADR 0027), on by default and dropped where the domain is not one
  interval.

### The profiles

- **`int`**: primitive operators; the full default surface.

- **`circular`** and **`delta`**: `+`, `-`, and `Neg` wrap (`wrapping_*` on primitive storage); no linear order.
  Circular profiles deny `ord`/`partial_ord` (`circular profiles do not support linear ordering`), clear the clamping
  constructors (no linear order to clamp into; ADR 0027), reject a counter API that a listed profile turned on
  (`profile = [counter, circular]`: no linear order to step through), and reject the `step` profile (`Step`'s successor
  laws cannot hold across wraparound; ADR 0019). They keep their conversions (`into_*`, `Into`, `try_into_*`): a
  conversion yields the value's representation, a sequence number's wire integer, not an order. `circular` always has
  `precedes`, `delta` never (ADR 0015).

- **`sequential`**: `+`, `-`, and `Neg` with checked arithmetic, failing with typekin's `Overflow` message, or reporting
  no result under `checked`.

- **`wrapping`**: `+`, `-`, `Neg` and the other operators wrap through physical `Wrapping<P>` storage
  (`WrapperWrapping`); linear order and the ordinary API stay. Why `Wrapping` storage belongs to this profile alone, and
  how `const` code lowers it, is ADR 0012. `circular` and `delta` wrap with `PrimitiveWrapping` on primitive storage.

- **`point`**: a position, with no arithmetic of its own: no point + point, point − point allowed (ADR 0015). On an
  `f32`/`f64` field it is a float point and also drops `Neg`, `Sum`, `Product`, and the `core_float`/`float_math`
  methods.

- **`nominal`**: a value that is only told apart from others (an identifier, a port, a header field). It keeps
  construction, `raw()`, `Eq`, `Hash`, `Debug`, `Copy`, `Clone`, and the `Within` source items every integer publishes
  (ADR 0026), and drops every operator, linear ordering, every conversion, radix formatting, `AsRef`, `FromStr`, `map`,
  comparison with the primitive, `core_int`, the counter API, and the clamping constructors. `with` turns the trait and
  group flags among them on again (`ord`, `into`, `fmt_hex_lower`, `from_str`, …), and a friend declaration of the
  primitive (`_(u16) -> Rel`) brings back the comparison; operators, `map`, the counter API, and the clamping
  constructors stay off.

  ``` rust
  #[typekin::nominal(with = display)]
  struct Port(u16);

  const HTTP: Port = Port::make(80);
  let http = Port::make(80);
  assert_eq!(http, HTTP);
  assert_eq!(http.raw(), 80);
  // Rejected by the types: `http + 1`, `http < http`, `http == 80u16`, `http.into_u32()`.
  ```

- **`counter`**: `sequential` without `+`, `-`, and `Neg`: a value that only steps by one (a revision, a generation).
  Its preset turns on the counter API below.

- **`limit`**: `int` without operators (`ADDITIVE_MATH` beside the restricted math), `Neg`, `core_int`, and the fallible
  conversions: a bound other values are checked against (a capacity, a retry budget), so no `limit * 2` can leave the
  domain at run time. It keeps linear ordering, the lossless conversions (ADR 0018), and comparison with its primitive
  on either side: its `primitive` column keeps `Rel`. `with = try_into` restores the fallible conversions.

  ``` rust
  #[typekin::limit(domain = 1..=65535)]
  struct PayloadLimit(usize);

  let limit = PayloadLimit::try_make(1024).unwrap();
  assert!(2048usize > limit);
  assert_eq!(limit.into_u64(), 1024);
  ```

- **`saturating`**: `+`, `-`, `*`, `/`, and `Neg` stop at the accepted domain's bounds (ADR 0016).

- **`version`**: `nominal` with linear ordering, selected only by `#[typekin::version]` (ADR 0017).

### Modifier profiles

- **`checked`** reports every failure instead of panicking. Its row only marks the type (`ProfileSpec::checked`), and
  `Cfg::resolve` sets the internal `PanicAt::Nothing` when any listed profile is `checked` (`Profile::checks`); what
  that does to operators, forms, and proofs is ADR 0008. `[sequential, checked]` and `[checked, sequential]` are the
  same type, and floats accept it beside `int` and `point`.
- **`step`** implements the nightly `core::iter::Step` (ADR 0019), and nothing else does: `range` is a preset flag that
  only `Cfg::settle_step` turns on. It is an error at its name (`Profiles::step_span`) without `with = nightly` (ADR
  0010: `` the `step` profile implements the nightly `Step`; add `with = nightly` ``), beside a circular profile, on a
  float, and where the type's step could fail under `checked`, which `Step::forward` cannot return: `Checked` and
  `Primitive` arithmetic always, wrapping arithmetic beside validation, `saturating` never. Beside `valid` callbacks it
  is an error at the first callback, and where the accepted domain is not one interval at every pointer width an error
  at the domain (`Maker::plan_step`).
- `version` and bitflag's `integral = [..]` take no profile, so they have neither.

### The counter API

- Four preset flags, `first`, `fn_next`, `fn_saturating_next`, and `fn_checked_next`, off by default. The `counter`
  preset turns them on, also in a list beside other profiles (`profile = [counter, limit]`); a circular profile after it
  is an error at `counter` (`Profiles::turning_on`), `version` clears them, and `nominal` after `counter` turns them
  off.
- `FIRST` is the least value of the validation's `Within` form (ADR 0026) at each pointer width, of the accepted domain
  where `refine` is given (ADR 0006), built without validation; it shares its emitter with `MIN` (ADR 0023). A
  validation without a form fails at the first callback, else the domain:
  `` `counter` needs the lowest valid value (`FIRST`) at expansion time, but … ``.
- `next(self)` is `self + 1` with checked arithmetic whatever the profile's, validated, and fails as an operator does: a
  panic by default, `Result<Self, Option<Raw>>` under `checked`. It skips validation only when the domain is one
  interval up to the type's maximum at every width (`successor_closed`, ADR 0005). `saturating_next` returns `self`
  where `next` fails; `checked_next` returns `None` there (ADR 0021). Neither panics on a failure nor changes its
  signature with `checked`.
- All three are `const` by the `Value` constness group (ADR 0010), which makes the validating helpers `const` too. Under
  `with = rt` the runtime's `Counter` trait provides them where it can express them (ADR 0038).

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

- Each profile but `int` and the modifiers has a fixed-profile entry point:
  `#[typekin::{circular, delta, sequential, wrapping, point, nominal, counter, limit, saturating, version}(...)]` ≡
  `#[typekin::integral(profile = NAME, ...)]`. Their arguments are `integral`'s, parsed at `Site::FixedProfile`, which
  rejects `profile` (`profile is selected by this macro`); profile settings go directly in the arguments. Lists of
  profiles need `integral`, so a checked or stepping counter is `#[typekin::integral(profile = [counter, checked])]` or
  `#[typekin::integral(profile = [counter, step], with = nightly)]`.
- `point` reads its field before parsing: an `f32`/`f64` field expands as `float(profile = point, ...)`. The other entry
  points reject a float field (`the circular profile requires an integer value field`), and `float` accepts only `int`,
  `point`, and `checked` (`float types support only the int, point, and checked profiles`).
- `profile = version` is an error naming `#[typekin::version]` (`ProfileSpec::entry_only`).
- `produce` and the profile's arithmetic apply to every right-hand side of an operator (ADR 0020).

## Rejected alternatives

- **`ProfileConfig` + `IntProfile` split.** The user: it does "not make sense. Each IntProfile instance must be a struct
  instance with the fields it needs."
- **One enum with a struct per profile** (`enum Profile { Int(Int), Circular(Circular), … }`). Implemented first and
  replaced by the `PROFILES` table: five of the structs held nothing but `settings`, and the facts were spread over
  `arithmetic()`, `preset_off()`, `from_name`, and the float checks. What the structs were for stays: a key a profile
  does not take is the generic unknown attribute.
- **A special-case error for keys from other profiles.** The user: each profile "must give the feel that each enum
  instance has its own unique parser unaware of others."
- **Making resolved `int` report `is_default()`, or a separate `enum Default { Integral }` tag.** "The whole point … was
  that `default != integral`. You can't cheat by having them equate." Default means different things for bitflag and
  text.
- **Parse a list, select one profile.** "Do not model `profile` internally as one enum selected from a list; model it as
  an ordered sequence of profile applications."
- **Last profile wins wholesale.** `[circular, point]` would revert to primitive arithmetic; the last profile that
  carries arithmetic wins instead.
- **Required `{}` bodies.** Dropped as noise.
- **Circular profiles dropping their linear conversions** (`into_*`, `Into`, `try_into_*`), as they drop ordering. A
  conversion yields the representation, not an order, and `raw()` stays either way, so dropping them would remove
  convenience without preventing linear use.
- **`#[typekin::int]`.** Implemented first and removed (`42b03b9`): `int` has no preset and the default arithmetic, so
  `#[typekin::integral]` already is that entry point.
- **Operators, `map`, the counter API, and the clamping constructors as user flags** (`with = math_xor`,
  `without = math_add`, `with = fn_next` on `int`, `without = first`). A caller could bring back what a profile removed
  (a circular type with bitwise operators, `+ 1` on a counter), so each profile needed denials guarding the explicit
  requests (`saturating`'s `%`, circular counters and clamping, unsigned `Neg`). The owner chose profiles as the only
  source; listing `counter` brings the counter API to another linear profile.
- **Group flags `arith`, `bitwise`, `neg`, or one `next` flag for the counter API.** They would re-enable operators or
  steps a profile removed, for the same reason.
- **Presets over the primitive's friendship flags** (`self_friend_rel`, `self_friend_math_ops`, `self_friend_math_bit`;
  the restricted profiles cleared them and `limit` set `Rel` again). They configured protocol plumbing rather than API;
  the `primitive` column states the same per profile, and a declared friend adds what a type wants (ADR 0024).
- **Fixed-profile entry points for the modifiers** (`#[typekin::checked]`). Every other profile would then need a
  checked or stepping twin; `integral(profile = [..])` composes them.
- **`Step` by flag** (`with = range`, or implied by `with = nightly` wherever a type can step). A type that could not
  step got none silently, and every nightly type gained a `Step` impl whose feature gate its crate then needed. Asked
  for by name, a type that cannot step fails at expansion rather than where a range is iterated.

## Consequences

- Fixed-profile entry points cannot layer; `integral(profile = [..])` can.
- A version cannot be layered (ADR 0017). A preset's trait and group flags can be turned on again with `with`, except
  linear ordering on a circular profile; operators, `map`, the counter API, the clamping constructors, and `Step` follow
  the profile list alone, so an operator set is chosen by profile (`profile = [circular, point]` rather than `circular`
  without `+`; ADR 0015).
- Mixed right-hand types with outputs of their own are hand-written impls (ADR 0020); a profile never varies per
  right-hand side.
