# ADR 0053: A literal macro for text

- Status: Accepted
- Date: 2026-12-02
- Related: `src/zz_lit.rs` (`LitMacro::building_with`, `built_arms`),
  `src/text.rs` (`TextFlag::LitMacro`, `Cfg::lit_macro`,
  `TextName::LiteralCheck`, `LiteralProven`, `LiteralProof`,
  `TextMaker::make_literal`, `literal_proof`, `lit_macro`,
  `TextCallback::const_condition`, `same_fn`); ADR 0002, ADR 0035, ADR 0045

## Context

Integral, float, bitflag value, and duration types get a literal macro (ADR
0002): `port!(443)` is checked at compile time and leaves no runtime check. Text
types had none, so a consumer wrote
`Url::try_make("http://x".to_owned()).expect("valid")`: a runtime check and a
panic path for a value fixed in the source. A text cannot be built in a constant
(`String::from` is not `const`), so the integral shape, which builds the wrapper
in a `const` item, does not carry over.

## Decision

- **Flag** `lit_macro` (`TextFlag::LitMacro`), with `lit_name` and `lit_path` as
  on integral. On by default where the text is validated, its whole validation
  is typekin's own const code (a literal `domain` or declarative constraints),
  and `konst_text_access` is on (the default `konst = stable`). Off by default
  beside `valid` callbacks: typekin cannot see whether a callback is `const fn`;
  an explicit `with = lit_macro` turns it on and rustc reports a non-const
  callback ("Typekin never drops const because of what validation calls"). An
  explicit flag beside `parsed` (`FromStr` is not const) or with
  `konst_text_access` off (`konst = none`) is an error at the flag; so are
  `lit_name` and `lit_path` without the macro. An unvalidated text gets it on
  request, as an unvalidated integral does.
- **A hidden check and a proof.**
  `__typekin_literal(value: &'static str) -> Option<__{Type}Literal>` is a
  `const fn` validating as `try_make` does: a literal `domain` by byte
  comparison (`str`'s `==` is not const on stable; `same_fn` is shared with the
  `typekin` friend check), then the declarative constraints through the existing
  const scan, then the callbacks. A `-> Reason` callback's result is tested with
  `Result::is_ok` and then `core::mem::forget`, so the const fn never drops a
  reason that needs a destructor; this holds on stable 1.97 for any reason type.
  `__{Type}Literal(&'static str)` is a `#[doc(hidden)]` tuple struct with a
  private field, declared beside the type (inside the `hide_in` module, outside
  the lint scope) and re-exported like the error types: only the check builds
  one, so calling the check at runtime is sound too.
- **A hidden runtime constructor**, `__typekin_literal_proven(proof) -> Self`,
  builds `Self(String::from(proof.0))` through `Validation::construct` with
  `Check::DebugOnly`: no validation in release, a `debug_assert!` of `is_valid`
  in debug builds. The warning word is `_proven`.
- **The expansion** (`LitMacro::building_with`): `name!("lit")` is a block with
  a `const _: () = { check };` item, which `cargo check` evaluates, and
  `Type::__typekin_literal_proven(const { check })`, then the guard. The check
  is `match Type::__typekin_literal(v) { Some(proof) => proof, None => panic }`
  with the usual message `{Type}: literal {verdict}: {tokens}` (ADR 0035), the
  verdict text's ingress verdict
  (`ChipName: literal rejected by len, chars: "SMC"`,
  `Proto: literal not in {"tcp", "udp"}: "icmp"`). `name!(const "lit")` keeps
  only the inline `const` block. The proof type is never named by the expansion,
  so a caller needs no import beyond the macro.

## Consequences

- `name!("lit")` is an expression, not a constant: the `String` is allocated at
  runtime, without a check or a panic path in release builds.
- A text type named like a prelude macro or keyword (`Format`, `Line`, `Ref`)
  with a default-on literal macro is now an error asking for `lit_name` or
  `without = lit_macro`, as for integral types.
- An inline `const` block in a non-generic function body is evaluated only by a
  build, not by `cargo check`; the `const _` item exists for `cargo check`, so
  the plain form evaluates the check twice at compile time.
- `rt` is unaffected: the check, the constructor, and the macro stay generated.
- Expansions of validated text examples grow the macro, the proof, and the two
  hidden functions.

## Rejected alternatives

- **A `const` item holding the proof**: it needs the proof's type written at the
  call site, which `macro_rules!` can only name through an import or a `$crate`
  path the macro does not know.
- **Only an inline `const` block**: `cargo check` would not report an invalid
  literal.
- **A public unchecked constructor from `&'static str`**: any caller could build
  an invalid value.
- **Rejecting `-> Reason` callbacks**: `mem::forget` makes them const-callable
  without dropping the reason.
