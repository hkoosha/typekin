# ADR 0057: Literal macro export names follow `lit_path`

- Status: Accepted
- Date: 2026-12-06
- Related: `typekin-macros/src/zmachinery/zz_lit.rs` (`Anchor`, `LitMacro::new`, `LitMacro::guard`, `guard_call`,
  `path_export`, `crate_path`, `hash_of`); ADR 0002, ADR 0053

## Context

A `pub` type's literal macro is a `#[macro_export]` `macro_rules!`, which rustc places at the crate root whatever module
declares it, and re-exports beside the type (ADR 0002). Two `pub` types named `Port` in different modules would both
export `port!` at the root, so the export was named `__typekin_{name}_{hash}`, the hash an FNV-1a of the type's name,
file, line, and column. The same hash named the guard method (`__typekin_lit_{hash}`) that rejects a same-named type
the expansion might resolve to at the call site.

That name is no naming scheme. It is opaque, and it changes when a line is added above the type, when the file is
renamed, or when the declaration moves within its module, while the type's path stays the same. A proc macro cannot
learn its module path (`module_path!()` expands after typekin, and a `#[macro_export]` name must be an identifier at
expansion), so without help it has nothing better. `lit_path = crate::net::Port` is that help: the user states the
type's crate-relative path, which typekin already parses and checks (`crate_path`).

## Decision

- **With `lit_path`, the export name is the path.** `__typekin__`, the macro name, then `__` and each module of the path:
  `lit_path = crate::net::tcp::Port` exports `port!` as `__typekin__port__net__tcp`, and `crate::Port` as
  `__typekin__port`. A path names one type, so the name is unique in the crate; it changes only when the path does.
  Modules are joined by `__`, not `_`, so `crate::a_b::Port` and `crate::a::b::Port` do not meet: snake_case
  identifiers hold no `__`, which keeps the name injective for them.
- **With `lit_path`, there is no guard.** The expansion names `$crate::net::tcp::Port`, which cannot resolve to another
  type at the call site. What the guard caught instead becomes a check beside the type: an anonymous constant holding a
  function that returns its argument, typed as the path, as the annotated type
  (`fn names_the_type<..>(it: crate::net::tcp::Port<..>) -> Port<..> { return it; }`, generics from the item). A
  `lit_path` naming another type is rustc's `mismatched types` at the declaration, even where the macro is never used.
- **Without `lit_path`, nothing changes**: the export is `__typekin_{name}_{hash}` and the guard
  `__typekin_lit_{hash}`.

## Consequences

- One naming scheme, not two. The hashed name is not a second scheme: it carries no information and promises nothing
  but uniqueness, so nothing can rely on it, any more than on a random number. Where the user names the path, the export
  has a name; where they do not, it has a unique token. The apparent cost of "two naming schemes" is not real.
- A `pub` type with `lit_path` can be expanded and diffed across edits that move it within its module: its export name
  and its check stay the same. Its macro can also be reached as `the_crate::__typekin__port__net!` from another crate,
  though the re-export beside the type remains the way to name it.
- A wrong `lit_path` fails at the declaration instead of at the first call site, as a type mismatch rather than a missing
  `__typekin_lit_…` method.
- Expansions of types with `lit_path` lose the guard `impl` and gain the anonymous constant.

## Rejected alternatives

- **Requiring `lit_path` for every `pub` type with a literal macro**: the hash would disappear from exports, at the cost
  of a key on every such type; the hash costs nothing where nobody reads the name.
- **Deriving the module path from the span's file**: inline `mod` blocks, `#[path]` attributes, `mod.rs` layouts, and
  items produced by other macros break the file-to-module mapping, and two inline modules of one file would collide.
- **`_` between modules** (`__typekin__port__net_tcp`): `crate::net_tcp::Port` and `crate::net::tcp::Port` would export
  the same name.
- **Keeping the guard beside `lit_path`**: the expansion's `$crate` path already resolves to one type; the guard would
  only repeat the hash this decision removes.
