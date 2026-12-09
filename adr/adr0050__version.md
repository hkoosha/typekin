# ADR 0050: `version`, a format or protocol version

- Status: Implemented; operator, counter, clamping, and `map` flags superseded by ADR 0068
- Date: 2026-11-29
- Related: `src/lib.rs` (`version`), `src/integral/profile.rs` (`ProfileKind::Version`, `ProfileSpec::entry_only`),
  `src/integral/cfg.rs` (`VersionCfg`, `Cfg::settle_version`, `Cfg::check_version`, `IntegralFlag::ARITHMETIC`,
  `IntegralName::CurrentConst`, `SupportedConst`, `IsSupportedFn`, `RequireSupportedFn`, `Unsupported`),
  `src/integral/items.rs` (`make_version`), `src/integral/error.rs` (`unsupported_error`), `src/zz_lib.rs`
  (`Key::Supported`, `Key::Current`, `Site::Version`, `Failure::Version`, `Messages::with_supported`),
  `src/domain/int.rs` (`Domain::resolve_as`, `Const::int_values`); PLAN.md §2 P6; ADR 0006, ADR 0011, ADR 0013, ADR
  0035, ADR 0043

## Context

File formats and RPC protocols carry a version number. Consumers declare it `nominal` without a `domain` on purpose: a
validated type fails inside the deserializer (`FormatVersion: value not in 1..=2`), before the reader can report the
version it found ("unsupported version 7; this build reads 1..=2") or fall back to an older reader. Each one then adds a
`CURRENT` constant and a hand-written support check that restates the supported range.

## Decision

- **A fixed-profile entry point**, `#[typekin::version(..)]`, on a tuple struct with one unsigned integer field (`u8` …
  `u128`, `usize`). It is a `ProfileKind::Version` row of `PROFILES`: the `nominal` preset without `ORDERING`, so a
  version keeps construction, `raw()`, `Eq`, `Hash`, `Debug`, `Copy`, `Clone`, and same-type `Ord`/`PartialOrd`
  (versions compare), and drops operators, conversions, radix formatting, `AsRef`, `FromStr`, `map`, and the `Within`
  source constants, as `nominal` does. Like the other fixed-profile entry points it rejects `profile`; it cannot be a
  facet.
- **Only its own macro selects it** (`ProfileSpec::entry_only`): `profile = version` on `integral` is an error naming
  `#[typekin::version]`, and `facet = version` is one too. Its keys need the entry point, and layering it under or over
  other profiles would bring back what it rules out.
- **Two required keys** (`Key::Supported`, `Key::Current`), parsed at a new `Site::Version` and nowhere else (an unknown
  attribute elsewhere):
  - `supported = SET`: the integral domain language (ADR 0006), resolved for the value type and folded per pointer width
    (ADR 0013) by the shared `Domain::resolve_as`. It is **not validation**: every raw value constructs (`make`,
    `try_make`, `of`) and deserializes. A set admitting every value or none is an error, as for `domain`.
  - `current = VALUE`: one constant of the domain language (a literal with an optional matching suffix, `u16::MAX`),
    typed like a domain bound (`Const::int_values`). Expansion fails at the constant unless it is a value of the raw
    type and lies in `supported` at every pointer width:
    ``` `current` is not in `supported`: 3 is outside `1..=2` ```, with
    `at 16-bit pointer width` appended where the widths disagree.
- **Generated API** (names from `IntegralName`; `make_version`):
  - `pub const CURRENT: Self`, per pointer width like `FIRST` and `MIN` (`per_width_const`), built without a check:
    expansion proved it in `supported`.
  - `pub const SUPPORTED: &'static str`, the set as written, like `DOMAIN`.
  - `is_supported(self) -> bool` and `require_supported(self) -> Result<Self, {Type}Unsupported>`, both `const` by
    `konst_value` (like `precedes` and `next`): the set's emitted condition on the raw value, no callback.
- **The error** (`unsupported_error`): `pub struct {Type}Unsupported(pub Raw)`, the version found as its raw value (ADR
  0035: payloads are raw types, never wider, none generic), deriving `Clone`, `Copy`, `Debug`, `PartialEq`, and `Eq` (no
  generated error derives `Hash`), with `message()` (`const` like `require_supported`), `Display` (`message()`, then `:`
  and the version), and `core::error::Error`. It is declared beside the item, outside the lint scope, and re-exported
  under `hide_in` (`error_names`), as the errors of `error = Name` are.
- **`error = Name` names that error** (`IntegralName::Unsupported`), default `{Type}Unsupported`. On `integral`,
  `error = Name` names the error of `try_make` and is an error where nothing is rejected; a version rejects nothing on
  ingress, so the key's only possible meaning here is the error a version does return. `try_make` keeps `nominal`'s
  `Result<Self, Raw>`, which is never `Err`, and `FromStr` (`with = from_str`) keeps `()`. `error = ()` is an error at
  the value: `require_supported` always returns a generated error.
- **Messages** follow ADR 0035 through a new `Failure::Version` row (`version`) whose verdict is `not in {supported}`
  (`Messages::with_supported`): `FormatVersion: version not in 1..=2`, and `Display` appends the version,
  `FormatVersion: version not in 1..=2: 7`. The message is not an ingress message (ingress never fails), so `noun`
  replaces `{Type}` as in every non-ingress message: `wire protocol: version not in 1..=3 | {5}: 4`.
- **What a version rules out**, each at its key or flag:
  - keys (`REJECTIONS` rows of `Site::Version`): `domain`, `refine`, `valid` (every raw value is accepted), `facet`,
    `produce`, `prove` (no operators), `panic_at`, `enforcement` (nothing in a version panics), and `message` (no
    ingress message; `noun` words the one message);
  - flags explicitly turned on: the operators, assignments, same-type and primitive arithmetic, `core_int`, and `range`
    (`IntegralFlag::ARITHMETIC`), the counter API (`first`, `fn_next`, `fn_saturating_next`), and `non_zero` (it would
    validate);
  - `Math` and `Bit` friends; `Make`, `Rel`, and `Within` friends stay. Everything else of `nominal` (`with = display`,
    `serde`, `from_str`, `self_friend_rel`, `hide_in`, `tree`, `konst`, `noun`, `unsafe_code`) is accepted as on
    `nominal`. There is no literal macro and no `MIN`, `MAX`, or `DOMAIN`: there is no validation domain.

### Deviations from PLAN.md

- The plan writes the supported set `1..=2`; a single value in a union is `{5}`, as in every domain (`1..=3 | {5}`), not
  `5`.
- "`E` carries the found value": the error carries the raw value, not `Self` (ADR 0035's rule that payloads are raw
  types; `Self` would tie the error's derives to the wrapper's flags). `FormatVersion::make(error.0)` rebuilds it.
- "`nominal` semantics, plus `Ord`. No arithmetic": `nominal` lets `with` re-enable operators; a version makes
  re-enabling them an error, so "no arithmetic" holds for every configuration.

## Consequences

- `Domain::resolve` delegates to `Domain::resolve_as`, which names the set and its remedy in its diagnostics; `domain`'s
  messages are unchanged.
- `Messages` has an optional supported set, set only for versions.
- Signed fields are rejected at the field type. A signed version would admit negative versions, which no format writes;
  widening later is compatible.
- Example `examples/my_version.rs`; its expansion `my_version_exp.rs` is a placeholder until the expansions are
  regenerated (PLAN.md L2).

## Rejected alternatives

- **`supported` as validation** (`domain` or `refine`): the deserializer would reject the version before the reader can
  report it, the problem this type solves.
- **`profile = version` on `integral`**: it would need `supported` and `current` there, and
  `profile = [circular, version]` or a later `int` would re-enable what a version rules out.
- **An enum error** (`Unsupported(Raw)`): one variant adds nothing; a tuple struct keeps `error.0` and the pattern
  `Name(raw)`.
- **`message = "..."` for the version's message**: ADR 0035 defines `message` as the ingress message; giving it a second
  meaning on one entry point would make it ambiguous.
- **`current` optional**: every version type writes some version; without `CURRENT` consumers would restate it.
- **`MIN` and `MAX` of `supported`**: `SUPPORTED` and `CURRENT` cover the messages and the writer; a reader that needs
  the oldest supported version can name it.
