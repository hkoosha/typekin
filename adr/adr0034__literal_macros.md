# ADR 0034: Literal macros

- Status: Accepted (implemented); the 2026-12-17 revision (the guard by declaration hash, text's literal functions per
  expansion mode): Accepted (not yet implemented)
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-17: the guard compares the published domain's declaration hash; text's
  check and constructor through the handle in the stable modes, through `TextKin` under `konst = nightly`)
- Related: `typekin-macros/src/zmachinery/zz_lit.rs` (`LitMacro`, `LitCfg::resolve`, `path_export`, `hash_of`),
  `typekin-macros/src/integral/cfg.rs` (`Cfg::lit_macro`), `typekin-macros/src/bitflag.rs` (`lit_macro`),
  `typekin-macros/src/text/cfg.rs` (`Cfg::lit_macro`), `typekin-macros/src/text/maker.rs` (`make_literal`),
  `typekin-macros/examples/my_lit.rs`, `typekin-macros/examples/my_text.rs`,
  `typekin-macros/src/ztests/e2e/test_lit.rs`, `typekin-macros/src/ztests/e2e/fx_lit.rs`,
  `typekin-macros/src/ztests/e2e/fx_compile_fail.rs`, `typekin-macros/src/ztests/unit/t_lit.rs`; ADR 0007, ADR 0010, ADR
  0013, ADR 0026, ADR 0030, ADR 0031, ADR 0032, ADR 0033, ADR 0041

## Context

A validated wrapper needs a way to write a constant whose validity is checked at compile time: `Port` with
`domain = 1..=1023 | 49_152..=65_535` should accept `443` and reject `0` in the build, not at runtime. `try_make` is
`const`, so the check itself is const evaluation of `try_make(v)` and a panic on `Err`; the questions are the spelling,
the expansion shape, the macro's name across modules, and what to do for text, which cannot be built in a constant
unless it borrows for `'static`.

Options for the spelling:

- **A. A generated method**: `Port::lit::<443>()`, a `const fn lit<const RAW: u16>() -> Self` whose body evaluates
  `try_make(RAW)` in an inline `const` block.
- **B. A typekin-exported macro**: `typekin::lit!(Port, 443)`.
- **C. A generated per-type macro**: `port!(443)`, named after the snake-cased type, expanding to a block-level `const`
  item.

## Decision

### Option C: one macro per type

``` rust
#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);

const HTTPS: Port = port!(443); // checked by `cargo check`
let ssh = port!(22);            // also checked by `cargo check`

#[typekin::integral(tree = Direction { In, Out }, domain = 1..)]
pub struct Packet<D: Direction>(u32);

fn first<D: Direction>() -> Packet<D> {
    return packet!(const 1);    // inline `const` block: generic contexts
}
let outbound = packet!([Out]: 7); // explicit generic arguments, `const` item
```

- A literal macro is the only literal syntax; typekin generates no `lit::<RAW>()` method.
- `name!(v)` expands to a block holding `const __TYPEKIN_LIT_{HASH}: T = match T::try_make(v) { … };` and yields it, so
  `cargo check` reports an invalid `v`, also inside function bodies. The constant is named with the declaration's hash
  (below): a block item shadows the caller's items of its name, so `v` could not name a `const VALUE` of the caller's
  under a fixed name. `name!(const v)` uses an inline `const` block instead, for a type that mentions generic parameters
  of the enclosing function (the block-level item cannot name them: E0401).
- A generic type also takes `name!([Args]: v)` (a `const` item of `T<Args>`) and `name!(const [Args]: v)`;
  `name!(const v)` infers the arguments. The `:` after the brackets, which no expression continues with, keeps a value
  that starts with `[` an expression: `name!(const [5, 6, 7][0])`. Where every type and const parameter has a default,
  `name!(v)` names the type without arguments; otherwise it is a `compile_error!` that shows the other forms.
- A rejected literal panics during const evaluation (E0080) at the call site with the type's literal message (ADR 0007):
  `{Type}: literal {verdict}: {tokens}`, the literal's tokens as written by `concat!` and `stringify!`, since a constant
  cannot format the value: `Port: literal not in 1..=1023: 0`, `Hex: literal not in 1..=255: 0x0`,
  `retry limit: literal not in 1..=10: 50` (with `noun`).

### Which types get one

- **Integral and float** (including the fixed-overlay entry points): by default exactly when the type validates and
  `try_make` is a `const fn` (flag `lit_macro`; `without = lit_macro` removes it). An unvalidated wrapper already has an
  infallible const `make`, so it gets the macro only on request (`with = lit_macro`). Where `try_make` is not `const`
  (`konst = none`, `konst = read` beside `valid` callbacks; ADR 0010), the default omits the macro, and an explicit
  `with = lit_macro` is an error: "`lit_macro` needs a const `try_make`, which `konst = none`, and `konst = read` beside
  `valid` callbacks, turn off; change `konst` or add `without = lit_macro`".
- **Bitflag value types** take `lit_macro`, `lit_name`, and `lit_path` through their nested `integral = [..]`; the
  enum's variants are already constants, so only the value type gets a macro. Asking for it where no value type is
  generated is an error ("the literal macro needs the generated value type").
- **Packed** records have none.
- **Text**: below.
- `lit_name` and `lit_path` without the macro are errors ("`lit_name` needs the literal macro").

### Names and export

- The macro is named after the snake-cased type (`Port` → `port!`); `lit_name = IDENT` renames it. A name that is a
  keyword or shadows a prelude macro is an error: a derived one asks for `lit_name` or `without = lit_macro` ("`Line`
  would generate `line!`, shadowing `core::line!`; …"), a chosen one fails at the key ("`lit_name = println` would
  generate `println!`, …; choose another name"): a macro shadowing `line!` or `write!` would silently change unrelated
  code in the module. A text named `Format`, `Line`, or `Ref` hits it too.
- Below `pub`, the macro is a `macro_rules!` made path-addressable by a `use` with the type's visibility (inside a
  hidden module, ADR 0013, `pub(crate)`, narrowed by the re-export beside the type). A `pub` type's macro is a
  `#[doc(hidden)] #[macro_export]` macro under a unique name, re-exported beside the type as `pub use … as name`,
  because rustc rejects absolute paths to macro-expanded exports.
- Without `lit_path`, the expansion names the type as written, resolved at the call site, and guards it by its
  declaration hash (revised 2026-12-17, in every expansion mode): the type publishes the hash in its domain
  (`with_declaration(HASH)`, ADR 0026), and the expansion asserts
  `<T as ::typekin::proof::IntKin>::DOMAIN.declaration() == HASH` in a constant (`FloatKin`, `TextKin` alike), so a
  different type of the same name in the caller's scope fails to compile: it publishes another hash or no domain of that
  kind. The hash does not depend on generic arguments, so the comparison also holds where they are inferred; the exact
  spelling for inferred arguments is settled when implemented. The export is `__typekin_{name}_{hash}`; the hash is
  FNV-1a over the type's name, its file relative to `CARGO_MANIFEST_DIR` (rustc names a file relative to its working
  directory or absolute, which differs between checkouts), line, and column, so same-named `pub` types in different
  modules do not collide at the crate root, and a checkout's location does not change the names.
- A `macro_rules!` that declares a `pub` type with its name written in the macro declares it at one location in every
  expansion, so the exports collide. Typekin reports that at the second declaration and recommends `lit_path`, where
  rustc would only report a duplicate macro. It remembers the hashed exports of the compilation in a process-wide set,
  each with its declaration's span (location and macro expansion), so the same declaration expanded again is no
  collision. Where the span names no file on disk (rust-analyzer, typekin's unit tests), locations tell declarations
  apart no better than the hash, and nothing is checked.
- **With `lit_path = crate::net::tcp::Port`**, a crate-relative path without generic arguments (anything else is an
  error: "lit_path must be a crate-relative path such as `crate::net::Port`"):
  - the expansion names `$crate::net::tcp::Port`, which cannot resolve to another type at the call site, so there is no
    guard;
  - a check beside the type proves the path names it: an anonymous constant holding a function that returns its
    argument, typed as the path, as the annotated type
    (`fn names_the_type<..>(it: crate::net::tcp::Port<..>) -> Port<..> { return it; }`, generics from the item). A
    `lit_path` naming another type is rustc's `mismatched types` at the declaration, even where the macro is never used;
  - the export name is the path: `__typekin__`, the macro name, then `__` and each module of the path, so
    `crate::net::tcp::Port` exports `port!` as `__typekin__port__net__tcp` and `crate::Port` as `__typekin__port`. A
    path names one type, so the name is unique in the crate, and it changes only when the path does. Modules are joined
    by `__`, not `_`: snake_case identifiers hold no `__`, which keeps the name injective (`crate::a_b::Port` and
    `crate::a::b::Port` do not meet).
- The macro's plumbing (the exported `macro_rules!` and text's hidden items below) keeps `__` names by default.
  `with = human_readable` removes the leading prefix, not the hash or `lit_path` separators. These names exist only for
  expansion, unlike the published domain other types read (`IntKin`, `FloatKin`, `TextKin`; ADR 0026).

### Text

A text cannot be built in a constant unless it borrows for `'static` (`String::from` is not `const`), so its macro
checks the literal in a constant and builds the value from a proof:

``` rust
#[typekin::text(len = 1..=8, chars = ascii_lowercase)]
pub struct ChipName(String);

let chip = chip_name!("smc");   // checked at compile time, built at runtime without a check

#[typekin::text(domain = {"draft", "published"})]
pub struct MyStage(&'static str);

pub const DRAFT: MyStage = my_stage!("draft");   // a `&'static str` text: a constant
```

- **Default.** On where the text validates, its whole validation is typekin's own const code (a literal `domain` or
  declarative constraints, ADR 0032), and `konst` is not `none`. Off by default beside `valid` callbacks: typekin cannot
  see whether a callback is a `const fn`. An explicit `with = lit_macro` turns it on, and rustc reports a non-`const`
  callback; under `konst = read` with callbacks, or `konst = none`, it is an error ("`lit_macro` needs a const literal
  check, …"). Beside `parsed` (`FromStr` is not `const`; ADR 0033) the explicit flag is an error at the flag. An
  unvalidated text gets it on request, as an unvalidated integral does.

- **A hidden check and a proof.** `literal(value: &'static str) -> Option<__{Type}Literal>` is a `const fn` validating
  as `try_make` does: a literal `domain` by byte comparison (`same`, since `str`'s `==` is not `const` on stable; shared
  with the `typekin` friend check), then the declarative constraints through their `const` scan, then the callbacks. A
  `-> Reason` callback's result is tested with `Result::is_ok` and then `core::mem::forget`, so the `const fn` never
  drops a reason that needs a destructor; this holds on stable 1.97 for any reason type. `__{Type}Literal(&'static str)`
  is a `#[doc(hidden)]` tuple struct with a private field, declared beside the type (inside the hidden module, outside
  the lint scope) and re-exported like the error types: only the check builds one, so calling the check at runtime is
  sound too.

- **A hidden constructor.** `literal_proven(proof) -> Self` builds the owner from the proof's `&'static str` (ADR 0031:
  moved for a `&'static str`, else converted) behind `debug_assert!(Self::is_valid(..))`: no validation in release. The
  warning word is `_proven`. It is a `const fn` exactly for a `&'static str` text whose `try_make` is `const`, so that
  text's macro yields a constant.

- **Where they live** (revised 2026-12-17, ADR 0041). A macro needs per-type `const` functions reachable from a type
  path, and calling a trait's method in a constant needs const trait methods, which are nightly-only:
  - in the stable modes (the default and `without = rt`) they are methods of the type's carrier, reached through the
    hidden handle `Type::__TYPEKIN` (ADR 0013), which only text types with a literal macro keep;
  - under `konst = nightly` they are `TextKin`'s const methods `literal(&str) -> Option<Self::Proof>` and
    `literal_proven(Self::Proof) -> Self`, the proof type an associated type, and the handle is gone.

  When const trait methods are stable, the stable modes take the trait route too and the handle goes, raising the
  `rust-version`.

- **The expansion** (`LitMacro::building_with`): `name!("lit")` is a block holding `const _: () = { check };`, which
  `cargo check` evaluates, then the constructor applied to `const { check }`, and the guard. The check is
  `match literal(v) { Some(proof) => proof, None => panic }` (each call through the route above) with the literal
  message, whose verdict is the type's ingress verdict: `ChipName: literal rejected by len, chars: "SMC"`,
  `Proto: literal not in {"tcp", "udp"}: "icmp"`, `EvenText: literal rejected by even_len: "abc"`. `name!(const "lit")`
  keeps only the inline `const` block. The expansion never names the proof type, so a caller needs no import beyond the
  macro. The type is never generic (ADR 0030), so there are no argument forms.

- In the runtime modes the check, the constructor, and the macro stay generated; only their route differs (above).

## Evidence

Probes from 2026-10-31 used a `macro_rules!` stand-in with the planned expansion against real typekin types:

+--------------------------------------+------------------------+-----------------------------+
| Probe                                | Inline `const { }`     | Block-item `const VALUE: T` |
+======================================+========================+=============================+
| integral, valid                      | ok                     | ok                          |
+--------------------------------------+------------------------+-----------------------------+
| float `domain = 0.0..=1.0`, valid    | ok                     | ok                          |
+--------------------------------------+------------------------+-----------------------------+
| bitflag value, valid                 | ok                     | ok                          |
+--------------------------------------+------------------------+-----------------------------+
| generic `Tagged<D>` in `fn f<D>`     | ok                     | E0401: outer generic param  |
+--------------------------------------+------------------------+-----------------------------+
| invalid, `const` item, `cargo check` | E0080                  | E0080                       |
+--------------------------------------+------------------------+-----------------------------+
| invalid, fn body, `cargo check`      | **not reported**       | E0080                       |
+--------------------------------------+------------------------+-----------------------------+
| invalid, fn body, `cargo build`      | E0080                  | E0080                       |
+--------------------------------------+------------------------+-----------------------------+
| invalid, generic fn, `cargo build`   | E0080 at instantiation | n/a                         |
+--------------------------------------+------------------------+-----------------------------+

A prototype `Port::lit::<443>()` (`const fn lit<const RAW: u16>()` with an inline `const` block) worked for integers.

## Rejected alternatives

- **Option A, `Port::lit::<RAW>()`.**
  - Floats cannot use it: `f32`/`f64` are not allowed as const-generic parameters, so `float` types would need a second
    spelling. A macro takes any expression and gives one spelling for integral, float, bitflag, and text values.
  - The error points into generated code: a rejected `RAW` fails inside typekin's `lit` body, while the macro reports
    E0080 at the call site.
  - `cargo check` misses it in function bodies: a const generic cannot reach a block-level item, so option A needs an
    inline `const` block, which `cargo check`, editor flycheck, and the testing crate's compile harness do not evaluate
    in function bodies. Only `cargo build` reports the bad literal.
  - Revisit it only as an integer-only addition beside the macro, accepting both drawbacks.
- **Option B, `typekin::lit!(Port, 443)`.** Typekin is a proc-macro crate and only generates code: it cannot export a
  `macro_rules!` for consumers, and a function-like proc macro has no type information, so it could only forward to
  `try_make` the same way a generated macro does.
- **Making `_or_panic` public.** It is still a runtime panic, and it conflicts with the naming and hiding rules.
- **No literal macro for text.** Implemented first, because owned `String` construction is not `const` on stable.
  Consumers then wrote `Url::try_make("http://x".to_owned()).expect("valid")`: a runtime check and a panic path for a
  value fixed in the source. The check needs no `String`, only the proof.
- **A `const` item holding the text proof.** It needs the proof's type written at the call site, which `macro_rules!`
  can only name through an import or a `$crate` path the macro does not know.
- **Only an inline `const` block for text.** `cargo check` would not report an invalid literal.
- **A public unchecked constructor from `&'static str`.** Any caller could build an invalid value.
- **Rejecting `-> Reason` callbacks in the literal check.** `mem::forget` makes them const-callable without dropping the
  reason.
- **Requiring `lit_path` for every `pub` type with a macro.** The hash would disappear from exports, at the cost of a
  key on every such type; the hash costs nothing where nobody reads the name.
- **Deriving the module path from the span's file.** Inline `mod` blocks, `#[path]` attributes, `mod.rs` layouts, and
  items produced by other macros break the file-to-module mapping, and two inline modules of one file would collide. A
  proc macro cannot learn its module path: `module_path!()` expands after typekin, and a `#[macro_export]` name must be
  an identifier at expansion.
- **`_` between modules (`__typekin__port__net_tcp`).** `crate::net_tcp::Port` and `crate::net::tcp::Port` would export
  the same name.
- **Keeping the guard beside `lit_path`.** The expansion's `$crate` path already resolves to one type; the guard would
  only repeat the hash `lit_path` removes.
- **A counter that tells colliding exports apart.** Its value depends on the order and number of expansions, which
  incremental builds and rust-analyzer change, so the export name would not be deterministic.
- **A guard method on the type, then a carrier guard behind the handle** (`__typekin_lit_{hash}(&self)`, then
  `lit_{hash}` on the carrier reached through `__TYPEKIN`, 2026-12-15; superseded 2026-12-17). An item on every type
  with a macro only to tell same-named types apart; the published domain's declaration hash checks the same without an
  item, and the handle stays only for text's literal functions in the stable modes.
- **`name!([Args] v)` without the `:`.** `name!(const [5, 6, 7][0])` read `5, 6, 7` as generic arguments and `[0]` as
  the value. Trying the expression arm first instead fails hard on arguments that are no expression
  (`['static, str, 3]`, `[Vec<u8>]`): `macro_rules!` does not backtrack out of a fragment parser's error.

## Consequences

- Invalid literals fail `cargo check` at the call site, also inside functions; a valid one leaves no runtime check or
  panic path (a text's value is built at runtime from the proof, checked only by `debug_assert!`).

- The block-level form cannot name generic parameters of the enclosing function; `name!(const v)` covers that case, at
  the price of being checked only by `cargo build` and at instantiation. For text, the plain form evaluates the check
  twice at compile time (the `const _` item and the inline block).

- Each type puts a macro name in the caller's namespace; keyword and prelude names need `lit_name`.

- The hashed export name carries no information and promises nothing but uniqueness, so nothing can rely on it; it
  changes when the declaration moves. Where the user names the path, the export has a stable name: a `pub` type with
  `lit_path` expands identically across edits that move it within its module, its macro can be reached as
  `the_crate::__typekin__port__net!` from another crate (the re-export beside the type stays the way to name it), and a
  wrong `lit_path` fails at the declaration as a type mismatch rather than at the first call site.

- Without a macro, `try_make` in a `const` item stays available:

  ``` rust
  const HTTPS: Port = match Port::try_make(443) {
      Ok(it) => it,
      Err(_) => panic!("443 is outside Port's domain"),
  };
  ```
