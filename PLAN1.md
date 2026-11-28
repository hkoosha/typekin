# PLAN1: failure messages and the opt-in error enum

Status (2026-11-28): design only, nothing implemented. Serde is out of scope; a
later plan reuses the messages built here (§9).

Relation to PLAN.md (design only): this plan builds the error enum that PLAN.md
§13 leaves as future work (L31). It replaces L32's two fixed wordings
("precondition failed", "postcondition failed") with per-type messages (D1), and
keeps L32's hard rules: messages are constant strings, never formatted, fixed
per panic site, and never carry the bad value.

## 1. Goal

- **Layer 0 (default).** Every runtime panic in generated code names its type,
  what failed, and that type's validation, as a string literal built at
  expansion. Instructions do not change, nothing is formatted, nothing
  allocates.
- **Layer 1 (opt-in, `error = Name`).** A generated enum `Name` carries the
  rejected value and the failure kind. `message()` returns Layer 0's literal,
  and `Display` writes it with the value. A switched API never returns a larger
  value than today, except text (§5.4), and its `Ok` path is
  instruction-identical to today's.

## 2. Decisions

- **D1 (user).** Message granularity is type × kind:
  `IntervalMs: value not in 200..=60000`, not one message per operator.
  `#[track_caller]` already gives the caller's line, so the operator name would
  repeat it.
- **D2 (user).** Pick the most performant option, with small binary size and no
  extra runtime cost. Consequences:
  - **D2a.** There is one `Invalid(raw)` for the domain and every callback
    together. Validation stays a single short-circuit condition, and nobody
    reports which conjunct failed.
  - **D2b.** `Arithmetic` merges overflow, a zero divisor and `MIN / -1`, as
    today's `None` does. Telling them apart would add a comparison.
  - **D2c.** `try_into_*` and `TryInto` keep `Result<Target, ()>`. The enum
    would grow `Result<u8, ()>` (2 bytes) to 8 bytes for a `u32` wrapper. Their
    only failure is "does not fit the target", and the caller picked the target.
  - **D2d.** The enum stores no `&'static str`. `message()` matches on the
    variant.
  - **D2e.** Which variants exist follows the configuration (validation,
    `from_str`, `panic_at`), not an analysis of which ones are reachable. A
    variant nobody constructs costs no code.
  - **D2f.** Panics never format. The value appears only through Layer 1's
    `Display`, and only when the caller formats it.
  - **D2g.** `Display` writes a parse failure's `IntErrorKind` with its `Debug`
    name (`InvalidDigit`) instead of a table of extra strings.
- **D3 (user).** A rejected text candidate moves into `Name::Invalid(String)`.
  In every case the original wrapper is consumed. The candidate is dropped
  (`error = ()`) or moved into the error, never restored and never cloned. This
  changes the AGENTS.md rule for this case only.
- **D4 (user).** A payload is never wider than the raw type. A failure without a
  raw-typed value carries nothing.
- **D5.** `error = ()` stays the default (today's API). `error = Ident`
  generates the enum under that name. A path or any other type is an error at
  the value.
- **D6.** Layer 0 keeps today's panic sites. Operators keep panicking inside
  `_or_panic`, so a custom `_or_panic` still intercepts them.
- **D7.** The literal macro's compile-time error uses the same message builder.

## 3. Failure sites today

| Site | Used by | Today |
|---|---|---|
| `_or_panic` | `make`, `of`, friend `make`, operator results, bitflag named values and `from_bits_retain` | `invalid value` |
| `_result_or_panic` | `core_*`, `float_math`, `Sum`, `Product` | `operation produced an invalid value` |
| `map` | `map` | `mapping operation produced an invalid value` |
| `Arithmetic::Checked` (`integral_compute.rs:266`) | `sequential` | `operation overflowed` |
| `StoragePlan::storage_expression` | `NonZero` storage | `zero cannot be stored by this integral type` |
| text `Add<&str>` | `+` | `invalid value from text addition` |
| text untrusted friend | `make_text` | `invalid value from untrusted text friend` |
| literal macro | `name!(v)` (compile time) | `` `v` is outside the domain of T `` |
| `try_make`, `try_map`, `try_of` | | `Result<Self, Raw>` |
| `FromStr`, all text `try_*` | | `Result<_, ()>` |
| operators below `panic_at = anything` | | `Result<T, Option<Raw>>` |

Unchanged: typekin's internal invariant messages
(`typekin closure proof violated`, `Within` violations,
`typekin packed field invariant violated`, layout assertions) and the
compile-time proof failures, which already name their types.

## 4. Layer 0: messages

### 4.1 Wording

A message is `{Type}: {subject} {verdict}`. `Type` is the identifier without
generics: the value type for bitflag, the record for packed.

| Validation | Verdict |
|---|---|
| domain (with `non_zero` folded in, as `domain_text()` does) | `not in {domain as written}` |
| callbacks | `rejected by {last segment}, {last segment}` |
| both | `not in {domain} or rejected by {callbacks}` |
| text literal set | `not in {"tcp", "udp"}` |
| packed | `has unclaimed bits set or an invalid field` |

| `Failure` | Subject | Sites | Example |
|---|---|---|---|
| `Value` | `value` | `_or_panic` | `IntervalMs: value not in 200..=60000` |
| `Result` | `operation result` | `_result_or_panic` | `IntervalMs: operation result not in 200..=60000` |
| `Map` | `map result` | `map` | `IntervalMs: map result not in 200..=60000` |
| `Overflow` | `arithmetic overflow` (no verdict) | `sequential` | `Seq: arithmetic overflow` |
| `Zero` | `zero cannot be stored` (no verdict) | `NonZero` storage | `Code: zero cannot be stored` |
| `TextAdd` | `text addition result` | text `+` | `Name: text addition result rejected by is_name` |
| `TextFriend` | `friend value` | text untrusted friend | `Name: friend value rejected by is_name` |
| `Literal` | `` `{v}` `` via `concat!(stringify!($value))` | literal macro | ``IntervalMs: `70000` not in 200..=60000`` |
| `Arithmetic` (Layer 1 only) | `operation has no result (overflow or division by zero)` | `_or_err(None)` | |
| `Parse` (Layer 1 only) | `text is not a {raw}` | `FromStr` | `IntervalMs: text is not a u32` |

### 4.2 Owners

- **`zz_lib::Failure`**, an enum with a `Named` table of subjects and the usual
  row-index assertion.
- **`zz_lib::Messages`**, built once per wrapper from the identifier and a
  verdict. It has `fn panic(&self, Failure) -> String` and, for Layer 1,
  `fn around_value(&self, Failure) -> (String, String)`: the two literal pieces
  `Display` writes on either side of the value. Both are built from the same
  parts, so they cannot drift apart.
  - Verdicts come from `ValidationCfg::verdict()` (integral, float, bitflag
    value), `TextValidation::verdict()`, and a packed override that packed sets
    on the `Cfg` it hands to `ekran_with`. Without the override, packed would
    show its private `_valid` callback.
  - Integral keeps `Messages` in `Ctx`, text in `TextMaker`, and bitflag builds
    one for its value type.
- **`OnInvalid::Panic`** takes the built literal (`String`) instead of
  `&'static str`, and `unwrap_or_panic` takes the literal.
- **`Translation::Unwrap`** loses its message. `translate` only decides whether
  a form exists and whether it panics or passes the failure on (ADR 0033);
  `make_or_panic` passes `Failure::Value`. The pattern matches at
  `integral.rs:1040`, `1144`, `1201` and `integral_compute.rs:156` become
  `Unwrap`.
- **`StoragePlan::storage_expression`** gets the `Zero` literal from its caller,
  because the storage plan doesn't know the type's name.
- **`LitMacro::checked`** builds `concat!("{Type}: `", stringify!($value),
  "` {verdict}")` from the same `Messages`.

### 4.3 Cost

- The code for `panic!("literal")` doesn't depend on the literal's text, so
  instructions don't change at any site.
- Read-only data gains one literal per (type, kind) actually instantiated. A
  generated item is only compiled where it is used, and identical literals
  merge. I estimate 40–120 bytes per literal and at most about five kinds per
  type; this still has to be measured.
- Acceptance: release builds of `my_u32`, `my_tcp`, `my_packed`, `my_text` and
  `my_flag` before and after. `.text` must keep its size; the `.rodata` growth
  is recorded in the ADR.

## 5. Layer 1: `error = Name`

### 5.1 Syntax and placement

```rust
#[typekin::integral(domain = 200..=60000, with = from_str, error = IntervalMsError)]
pub struct IntervalMs(u32);
```

- **Accepted** at the integral root, the fixed-profile entry points, `float`,
  `text`, `packed` (a new key for `Site::Packed`), and bitflag's
  `integral = [..]` (for the value type). It is wrapper-wide. Facet and profile
  bodies already reject unknown keys.
- **Rejected** at the value, each with its own `src/unit` diagnostic:
  - a path or a non-unit type other than an identifier;
  - a configuration under which nothing can fail (the enum would have no
    variants);
  - a duplicate key.
- **Placement.** The enum has the wrapper's visibility and is emitted in the
  declarations section after the item. Under `hide_in` it lives in the private
  module and is re-exported with `$vis use` beside the type, as bitflag does
  with its value type. It is never generic, because its payload is the raw type.

### 5.2 The enum (integral, float, packed, bitflag value)

```rust
/// Why a `IntervalMs` could not be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] // floats: PartialEq only
pub enum IntervalMsError {
    /// Validation rejected the raw value.
    Invalid(u32),
    /// The operation has no result: overflow or division by zero.
    Arithmetic,
    /// `FromStr` could not parse the text as a `u32`.
    Parse(::core::num::IntErrorKind), // floats: `Parse` without payload
}

impl IntervalMsError {
    pub const fn message(&self) -> &'static str { /* match: Layer 0 literals */ }
}
impl ::core::fmt::Display for IntervalMsError { /* pieces around the value */ }
impl ::core::error::Error for IntervalMsError {}
```

| Variant | Present when | Built by |
|---|---|---|
| `Invalid(Raw)` | there is validation (domain, `valid`, `non_zero`, packed) | `try_make`, `try_map`, `try_of`, `FromStr` after parsing, `_or_err(Some)` |
| `Arithmetic` | `panic_at` is below `anything` | `_or_err(None)` |
| `Parse(IntErrorKind)` / `Parse` | `from_str` is on | `FromStr` |
| `Empty`, `InvalidHex`, `UnknownName` | bitflag value type with `from_str` | the value type's `FromStr` |

- **Copy.** `IntErrorKind` is `Copy` (checked in core's source), so numeric
  errors stay `Copy`, as ADR 0026 requires. `ParseFloatError` exposes no kind,
  so float `Parse` carries nothing.
- **`message()`** is `const` under the same `konst_*` setting as `try_make`
  (`Konsts::TryMake`).
- **`Display`** writes, for example,
  `IntervalMs: value 70000 not in 200..=60000`: Layer 0's two pieces with the
  raw value between them, and `IntervalMs: text is not a u32 (InvalidDigit)` for
  a parse failure. Integer formatting is linked only if `Display` is used.

### 5.3 What switches

| API | Today | With `error = Name` |
|---|---|---|
| `try_make`, `try_map` | `Result<Self, Raw>` | `Result<Self, Name>` |
| `try_of` and the friend protocol's `Make::try_make` | `Result<Target, Raw>` | `Result<Target, Name>` |
| `FromStr::Err` | `()` | `Name` |
| operators, forwards, `Sum`, `Product` below `anything` | `Result<T, Option<Raw>>` | `Result<T, Name>` |
| `try_into_*`, `TryInto` | `Result<Target, ()>` | unchanged (D2c) |
| `checked_*`, `_make` | `Option` | unchanged |
| panicking forms | Layer 0 message | unchanged |

Plumbing:

- `Ctx::failure` becomes `Name`. It stays the one owner of "the error in a
  passed-on `Result`", and `zz_conv` reads it as it does today.
- `_or_err` maps `None` to `Arithmetic` and a rejected value to `Invalid(raw)`.
  The branches are the same as today.
- `zz_friend::Construction` carries the error type for `Make::try_make`.
- `try_make` and `try_map` use `OnInvalid::Err(quote! { Name::Invalid(it) })`.

### 5.4 Text

- **The enum.** `enum NameError { Invalid(String) }`, using the configured
  `std`/`alloc` path. It derives `Clone`, `Debug`, `PartialEq` and `Eq`, and
  implements `Display` (`Name: value "x" rejected by is_name`, the value written
  with `{:?}`) and `core::error::Error`.
- **What switches:** `try_make`, `try_from_str`, `map`, the `try_*` edit
  forwards (`try_push` … `try_retain`), `try_remove` and `try_pop`.
- **Ownership.** Each one checks `is_valid(&value)` and then moves the candidate
  into `Ok(Self(value))` or `Err(Name::Invalid(value))`. Nothing is cloned,
  nothing allocated, nothing restored, and the original wrapper is consumed by
  value (D3).
- **Size.** Two `String`s share no niche, so `Result<Name, NameError>` is 32
  bytes against today's 24. Both are returned through memory, and the rejection
  path saves the deallocation it does today. `try_remove` and `try_pop` don't
  grow, because the `char`'s niche holds the tag.
- **Text `+` and the untrusted friend** keep panicking with Layer 0 messages.

### 5.5 Cost guarantees and how they are shown

- **Return sizes**, expected from niche layout, to be confirmed by tests.
  "Today" is `Result<Self, Raw>` for `try_make`, `Result<Self, ()>` for
  `FromStr`, and `Result<Self, Option<Raw>>` below `anything`; `Name` holds
  every variant the configuration allows.

  | Shape | Today | With `Name` |
  |---|---|---|
  | `try_make` on `u8` / `u32` / `u64` / `u128` / `f64` | 2 / 8 / 16 / 32 / 16 | same |
  | `try_make` with `NonZeroU32` storage | 8 | 8 |
  | `FromStr` on `u8` / `u32` | 2 / 8 | same |
  | operator below `anything` on `u32` | 8 | 8 |
  | text `try_make` | 24 | 32 (§5.4) |

- **Assembly.** A new `asm_case_error.rs` module compares `try_make`, `FromStr`
  and an operator below `anything` under `error = Name` with hand-written code
  returning the same enum. Opt-levels 1, 2, 3 and s must match, with z in its
  own module. Opt-level 0 must differ.

- **`no_std`.** `error = Name` cases go into the `no_std_core` fixture:
  `IntErrorKind` and `core::error::Error` are both in core.

## 6. Phases

1. **P1, Layer 0 for all families.**
   - Files: `zz_lib.rs` (`Failure`, `Messages`, `OnInvalid`), `integral_cfg.rs`
     (`Translation`), `integral.rs` (`Ctx`, `storage_expression`),
     `integral_items.rs`, `integral_forward.rs`, `integral_compute.rs`,
     `text.rs`, `bitflag.rs`, `packed.rs`, `zz_lit.rs`.
   - Regenerate every affected `examples/*_exp.rs` with its own
     `just <name>-expand`, then `cargo +nightly fmt`. Not `just all` and not
     `just <name>`: those reformat README.
2. **P2, Layer 1 for integral, float and packed.**
   - The `Key::Error` value parser replaces `parse_unit_error` and returns
     `ErrorChoice::{Unit, Named(Ident)}`.
   - Add the `IntegralName::ErrorType` names key (a name the user chose), the
     enum emitter in the declarations section, the plumbing from §5.3, and
     packed's new key.
3. **P3, Layer 1 for text** (§5.4).
4. **P4, Layer 1 for the bitflag value type.** Accept the key in
   `integral = [..]`, and give `flag_parse_body`'s failures their variants.
5. **P5, docs.**
   - New ADR 0035 (this design, the size table, the measured `.rodata` cost),
     plus the consequences in ADR 0026 and ADR 0028.
   - AGENTS.md: the "Only `error = ()`" rule, the text mutation rule (D3), and
     the `panic_at` error type.
   - PHILOSOPHY "Error Types Stay Concrete".
   - The `error` key in the `lib.rs` docs for every family.
   - A new example (`just new error` → `examples/my_error.rs`) and its
     expansion.
   - README stays as it is unless you explicitly ask for a change.

## 7. Tests

**P1:**

- Update the panic expectations in `test_float.rs` (90, 99, 152, 674, 689, 826,
  838, 858) and `test_integral_neg.rs` (39, 47), the literal-macro expectations
  in `fx_compile_fail.rs` (237, 250, 263), and the eleven `NonZero` message
  copies in `asm_case_domain_int.rs` (now per type, so linked comparisons still
  merge the strings).
- New e2e `should_panic` tests, each separately named:
  - one per `Failure` kind;
  - one per verdict shape (domain, callbacks, both, text set, packed);
  - bitflag `from_bits_retain`.

**P2–P4:**

- e2e, each separately named:
  - every variant from every API that builds it;
  - `message()` and `Display` text;
  - `size_of` against today's shapes (§5.5);
  - `?` into `Box<dyn core::error::Error>`;
  - an exhaustive `match` that compiles only when the configuration leaves a
    variant out (D2e);
  - text: an `AllocationWatch` on the candidate's buffer shows that
    `Err(Invalid(s))` keeps the same pointer and frees it exactly once when
    dropped.
- `src/unit`: the §5.1 diagnostics.
- Fixtures: the `no_std_core` and assembly cases from §5.5.

## 8. Checks per phase

```sh
cargo +nightly fmt -- --check
cargo +nightly clippy --locked --lib -- -D warnings
cargo +nightly test --locked --no-default-features
cargo +nightly test --locked            # P1 and P2: assembly and fixtures
```

- Diff the `expandem` output of every `src/e2e` file with a typekin attribute
  before and after. In P1 only panic literals change; in P2–P4 only types with
  `error = Name` change.
- At the end of P1, the size measurement from §4.3.

## 9. Not in this plan

- **Serde.** It will reuse `Messages` (`Unexpected` plus the expectation
  literal) in its own plan.
- **The bad value in panic messages.** L32/§13 says that could only be an opt-in
  callback outside the inlined code.
- **A `#[track_caller]` `Location` in the error** (ADR 0026's open option).
- **A caller-supplied error type or one shared error type per crate.** Callers
  combine errors from several types with their own `From` impls, which is also
  where call-site context such as `dial {uid}` belongs.
