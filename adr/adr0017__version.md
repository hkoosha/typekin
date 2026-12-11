# ADR 0017: `version`, a format or protocol version

- Status: Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-10)
- Related: `typekin-macros/src/lib.rs` (`version`), `typekin-macros/src/integral/profile.rs` (`ProfileKind::Version`,
  `ProfileSpec::entry_only`), `typekin-macros/src/integral/cfg.rs` (`VersionCfg`, `Cfg::settle_version`,
  `Cfg::check_version`), `typekin-macros/src/integral/flags.rs` (`IntegralFlag::ARITHMETIC`, `IntegralFlag::COUNTER`),
  `typekin-macros/src/integral/items.rs` (`make_version`), `typekin-macros/src/integral/error.rs` (`unsupported_error`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`Key::Supported`, `Key::Current`, `Site::Version`, `Failure::Version`,
  `Messages::with_supported`), `typekin-macros/src/domain/int.rs` (`Domain::resolve_as`, `Const::int_values`),
  `typekin-macros/examples/my_version.rs`, `typekin-macros/src/ztests/e2e/test_version.rs`; ADR 0002, ADR 0003, ADR
  0007, ADR 0010, ADR 0013, ADR 0014, ADR 0023, ADR 0024, ADR 0026

## Context

File formats and RPC protocols carry a version number. Consumers declare it `nominal` without a `domain` on purpose: a
validated type fails inside the deserializer (`FormatVersion: value not in 1..=2`), before the reader can report the
version it found ("unsupported version 7; this build reads 1..=2") or fall back to an older reader. Each one then adds a
`CURRENT` constant and a hand-written support check that restates the supported range.

## Decision

- **A fixed-profile entry point**, `#[typekin::version(..)]`, on a tuple struct with one unsigned integer field (`u8` …
  `u128`, `usize`); any other field fails with `a version is an unsigned integer: u8, u16, u32, u64, u128, or usize`. It
  is a `ProfileKind::Version` row of `PROFILES` (ADR 0014): the `nominal` preset without `ORDERING`, so a version keeps
  construction, `raw()`, `Eq`, `Hash`, `Debug`, `Copy`, `Clone`, and same-type `Ord`/`PartialOrd` (versions compare),
  and drops operators, conversions, radix formatting, `AsRef`, `FromStr`, and `map`, as `nominal` does. Like every
  integer wrapper it publishes the `Within` source items (ADR 0026).
- **Only its own macro selects it** (`ProfileSpec::entry_only`): `profile = version` on `integral` is an error
  (`the version profile is its own macro; use #[typekin::version]`), and its arguments reject `profile` as every
  fixed-profile entry point does. Its keys need the entry point, and layering it under or over other profiles would
  bring back what it rules out.
- **Two required keys** (`Key::Supported`, `Key::Current`), parsed at `Site::Version` and nowhere else (an unknown
  attribute elsewhere); a missing one fails with `` a version needs `supported = SET`, the versions this build reads ``
  or `` a version needs `current = VALUE`, the version this build writes ``:
  - `supported = SET`: the integral domain language (ADR 0002), resolved for the value type and folded per pointer width
    (ADR 0003) by the shared `Domain::resolve_as`, which names the set and its remedy in its diagnostics. It is
    **not validation**: every raw value constructs (`make`, `try_make`, `of`) and deserializes. A set admitting every
    value or none is an error, as for `domain`.
  - `current = VALUE`: one constant of the domain language (a literal with an optional matching suffix, `u16::MAX`),
    typed like a domain bound (`Const::int_values`). Expansion fails at the constant unless it is a value of the raw
    type and lies in `supported` at every pointer width: `` `current` is not in `supported`: 3 is outside `1..=2` ``,
    with `at 16-bit pointer width` appended where the widths disagree.
- **Generated API** (names from `IntegralName`; `make_version`):
  - `pub const CURRENT: Self`, per pointer width like `FIRST` (ADR 0014) and `MIN` (ADR 0023), built without a check:
    expansion proved it in `supported`.
  - `pub const SUPPORTED: &'static str`, the set as written, like `DOMAIN`.
  - `is_supported(self) -> bool` and `require_supported(self) -> Result<Self, {Type}Unsupported>`, both `const` by the
    `Value` constness group (ADR 0010), like `precedes` and `next`: the set's emitted condition on the raw value, no
    callback.
- **The error** (`unsupported_error`): `pub struct {Type}Unsupported(pub Raw)`, the version found as its raw value. It
  has the shape of every generated error (ADR 0007): raw payload, `message()` (`const` like `require_supported`),
  `Display`, `core::error::Error`, the derives its payload allows, declared beside the item in its hidden module and
  re-exported with it (ADR 0013). `FormatVersion::make(error.0)` rebuilds the version.
- **`error = Name` names that error** (`IntegralName::Unsupported`), default `{Type}Unsupported`. On `integral`,
  `error = Name` names the error of `try_make` and is an error where nothing is rejected; a version rejects nothing on
  ingress, so the key's only possible meaning here is the error a version does return. `try_make` keeps `nominal`'s
  `Result<Self, Raw>`, which is never `Err`, and `FromStr` (`with = from_str`) keeps `()`. `error = ()` is an error at
  the value: `require_supported` always returns a generated error.
- **Messages** follow ADR 0007 through the `Failure::Version` row (`version`), whose verdict is `not in {supported}`
  (`Messages::with_supported`, the only `Messages` with a supported set): `FormatVersion: version not in 1..=2`, and
  `Display` appends the version, `FormatVersion: version not in 1..=2: 7`. The message is not an ingress message
  (ingress never fails), so `noun` replaces `{Type}` as in every non-ingress message:
  `wire protocol: version not in 1..=3 | {5}: 4`. A single value in a union is written `{5}`, as in every domain.
- **What a version rules out**, each at its key or flag:
  - keys (`REJECTIONS` rows of `Site::Version`): `domain`, `refine`, `valid` (every raw value is accepted), `produce`,
    `prove` (no operators), and `message` (no ingress message; `noun` words the one message). It takes no `profile`, so
    neither the `checked` nor the `step` profile (ADR 0014): nothing in a version panics or steps;
  - flags explicitly turned on that compute: `assign`, `self_math`, `self_bit`, and `core_int`
    (`IntegralFlag::ARITHMETIC`: `` a version has no arithmetic; remove `with = core_int` ``), and `non_zero` (it would
    validate). The operators, `range`, and the counter API are preset flags no `with` names, and `Cfg::check_version`
    clears the counter API (`COUNTER`), so "no arithmetic" holds for every configuration;
  - `Math` and `Bit` friends (`` give the friend `Make` or `Rel` instead of `Math` ``); `Make`, `Rel`, and `Within`
    friends stay (ADR 0024, ADR 0026). Everything else of `nominal` (`with = display`, `serde`, `from_str`, `tree`,
    `konst`, `noun`, `unsafe_code`) is accepted as on `nominal`. There is no literal macro and no `MIN`, `MAX`, or
    `DOMAIN`: there is no validation domain.

``` rust
#[typekin::version(supported = 1..=2, current = 2, with = display)]
struct FormatVersion(u16);

let found = FormatVersion::make(7);
assert!(FormatVersion::CURRENT.is_supported());
assert!(FormatVersion::make(1) < FormatVersion::CURRENT);
let error = found.require_supported().unwrap_err();
assert_eq!(error.0, 7);
assert_eq!(error.message(), "FormatVersion: version not in 1..=2");
assert_eq!(error.to_string(), "FormatVersion: version not in 1..=2: 7");
assert_eq!(FormatVersion::SUPPORTED, "1..=2");
```

## Rejected alternatives

- **`supported` as validation** (`domain` or `refine`): the deserializer would reject the version before the reader can
  report it, the problem this type solves.
- **`profile = version` on `integral`**: it would need `supported` and `current` there, and a later profile in the list
  would bring back what a version rules out (`counter`'s steps, `step`'s `Step`).
- **The error carrying `Self`**: payloads are raw types (ADR 0007), and `Self` would tie the error's derives to the
  wrapper's flags.
- **An enum error** (`Unsupported(Raw)`): one variant adds nothing; a tuple struct keeps `error.0` and the pattern
  `Name(raw)`.
- **`message = "..."` for the version's message**: `message` is the ingress message (ADR 0007); giving it a second
  meaning on one entry point would make it ambiguous.
- **`current` optional**: every version type writes some version; without `CURRENT` consumers would restate it.
- **`MIN` and `MAX` of `supported`**: `SUPPORTED` and `CURRENT` cover the messages and the writer; a reader that needs
  the oldest supported version can name it.
- **Signed versions**: a signed field would admit negative versions, which no format writes; widening later is
  compatible.

## Consequences

- `Domain::resolve` delegates to `Domain::resolve_as`; `domain`'s messages are unchanged.
- `Messages` has an optional supported set, set only for versions.
- Example `examples/my_version.rs` and its expansion `my_version_exp.rs`.
