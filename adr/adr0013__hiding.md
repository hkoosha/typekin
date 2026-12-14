# ADR 0013: Hiding

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-13)
- Related: `typekin-macros/src/zmachinery/zz_hide.rs` (`HideIn`, `ModuleName`, `HideCfg`, `Imports`, `callback`,
  `Envelope::emission`, `rewrite_child_paths`, `inner_visibility`, `Envelope`, `reparse`), `typekin-macros/src/lib.rs`
  (`expand_hideable`), `typekin-macros/src/zmachinery/zz_lib.rs` (`check_attributes`,
  `ValidationCfg::isolate_callbacks`), `typekin-macros/src/ztests/unit/t_hide.rs`,
  `typekin-macros/src/ztests/e2e/test_hide.rs`, `typekin-macros/src/ztests/e2e/fx_hide.rs`,
  `typekin-macros/src/ztests/e2e/fx_compile_fail.rs` (`GENERATED_BINDING_SHADOWED`); ADR 0001, ADR 0004, ADR 0005, ADR
  0011, ADR 0012, ADR 0018, ADR 0024, ADR 0026

## Context

A private value field is still reachable from the defining module: that module can call the tuple constructor `Port(0)`
or write `.0` and skip validation. Sealing typekin's own generated traits in an anonymous `const _: () = { … }` scope
does not protect the type's own field, and neither does a named module for `friends` whose user paths are rewritten to
`super::X`.

Such a value is not just wrong. Generated code trusts the domain: proven results construct through `_proven` (ADR 0005),
`Within` sources through `_within` (ADR 0026), enum, niche, pattern, and `NonZero` storage hold only valid values (ADR
0012), and under the default `unsafe_code = allow` reads assume the hull (ADR 0011). A value outside the domain is then
undefined behavior, reached from safe code in the defining module, and under `unsafe_code = deny` an invalid value that
spreads through proven results and conversions.

## Decision

- Hiding is always on for `integral` and its fixed-profile entry points, `float`, `text`, `packed`, and the `bitflag`
  root, and no key configures it. The item and all generated code move into `#[doc(hidden)] mod __snake_name`, which
  holds the item first, then the generated code; `$vis use` re-exports the type at the call site (bitflag: the enum and
  the value type; packed: the record and its values struct; also the generated error types and the literal macro).

- By default the module is named `__` plus the snake-cased type name (a raw identifier's `r#` stripped), resolved
  through the shared names table (`ModuleName`, ADR 0001). `with = human_readable` omits the reserved prefix. Two types
  whose names snake-case alike (`HTTPServer`, `HttpServer`) cannot be hidden in one module: both expansions declare
  `__http_server`, and an expansion cannot see its sibling to report it, so rustc reports the duplicate module (E0428);
  rename one type or move it to another module.

- The item's visibility moves one level deeper (private → `pub(super)`, `pub(super)` → `pub(in super::super)`,
  `pub(in path)` re-anchored, `pub`/`pub(crate)` unchanged), so privacy checks see the same nominal visibility as
  without hiding. A field's restricted visibility is re-anchored the same way; `pub(self)` stays private to the module,
  as an unmarked field does.

- The caller's names reach into the module only where the expansion names them, as narrowly as each name allows
  (`zz_hide::Imports`, the greatest any part of an expansion needs):
  - `None`: nothing is imported. A relative `valid` callback resolves through an expression-local glob import,
    `({ use super::*; check })(value)` (`zz_hide::callback`), which wins over every generated name around the call while
    its argument keeps its own; a bitflag discriminant naming the caller's items is wrapped the same way, and a text's
    field type (`String`, `Box<str>`, `Arc<str>` as imported) is written by its `::std`/`::alloc` path in the module and
    checked against the written one at the call site (`const _: fn(T) -> Written = T::into_inner;`).
  - `Block`: where a friend, a `produce` callback or type, a relative `rt_path`, a packed wrapper field, or (text)
    `parsed` is named, the glob covers the generated items' whole `const _` scope, and their bindings stay reserved (ADR
    0001). Text keeps the impls that name none of them in a scope of their own; an embedded tree imports only around a
    leaf binding that names a caller type.
  - `Module`: the module itself holds the glob after the item, where a declaration beside the item names a caller type
    (a text error's foreign payload, a packed values struct of wrapper fields), where the item is generic (its bounds
    are written in the caller's scope, and its parameters must win over a caller's items of their names, which an inner
    glob would shadow), and where the item's, its fields', or its variants' documentation may hold an intra-doc link (a
    `[`, or a `#[doc]` that is no literal), which rustdoc resolves in the module that declares the item.

  Anchored paths (`::`, `crate`, `self`, `super`, `Self`, `$crate`) and primitives need nothing. Generated bindings are
  released where no caller name reaches (ADR 0001). Paths starting with `self::` or `super::` gain one level, in both
  the configuration and the item: `expand_hideable` parses both again after `rewrite_child_paths`. `crate::` and `::`
  paths are not changed.

- Paths inside visibilities (`pub(in …)`) are not rewritten up front. A visibility in the configuration may apply at the
  call site (an embedded tree's re-exports) or one level deeper (its nodes, a hidden item's fields), so each consumer
  re-anchors its own (`inner_visibility`). Rewriting them up front moved a tree's re-exports one module too high.

- String literals are not rewritten: typekin cannot know which strings are paths. The attributes an item takes (doc
  comments, lint attributes, and standard derives; `check_attributes`) hold no paths in strings.

- `HideIn` keeps two values: `Default`, which every configuration gets, and `Off`, the unhidden expansion, which only
  typekin's own unit tests set on a parsed configuration to read the generated tokens. Its documentation records why no
  configuration selects it: an unhidden private field makes the undefined behavior above reachable.

``` rust
#[typekin::integral(domain = 1.., valid = is_port)]
struct Port(u16);

// Expands to (abridged):
#[doc(hidden)]
mod __port {
    pub(super) struct Port(::core::num::NonZeroU16);
    const _: () = {
        // generated impls, which alone can reach `.0`:
        // `if ({ use super::*; is_port })(value) { .. }`
    };
}
#[allow(unused_imports)]
use __port::Port;
```

## Rejected alternatives

- **A `hide_in` key** (`hide_in = name` for the module name, `hide_in = none` for the unhidden expansion). Nobody needs
  to name the module, and `none` reopens the hole hiding closes: the defining module could store a value outside the
  domain, which the generated code trusts, so under `unsafe_code = allow` it is undefined behavior rather than a wrong
  value.
- **`hide_in = none` only beside `unsafe_code = allow`.** The unsoundness needs no `unsafe` in the user's code; safe
  code in the defining module suffices, and `unsafe_code = deny` still keeps proofs and `NonZero` storage.
- **Item `pub` inside the module (the embedded-tree shape).** Tried first. It is a hard E0446 ("private type in public
  interface") for private `produce` outputs and other private types in associated types, e.g.
  `impl Add for OutputSource { type Output = OperatorOutput; }`. The visibility is re-anchored instead.
- **Per-path `super::` prefixing (`friendship::parent_path`).** It cannot reach bounds, `where` clauses, or attribute
  tokens, and a prefixed name no longer finds the prelude (`super::String`). Imports scoped to where names occur do.
- **`use super::*` at the top of the module for every expansion.** The first design. Every generated binding then met
  every caller name, so all of them had to stay `__`-prefixed, and a caller's `const __value` (or another macro's)
  silently turned a refutable binding into a constant pattern. Scoping the import confines both to the code that names
  the caller's items.
- **Shadowing generated names with dummy items in each importing block.** It would neutralize collisions, but it needs a
  list of every binding name, and it hides a caller's reserved name rather than reporting it.
- **Callback bridges for fn-local declarations** (trait impls at the call site, which can name fn-local items). The
  struct's own bounds and the friend types would still have to be named inside the module, and every bridge callable
  from outside the module is also callable by the defining module. Fn-local declarations therefore cannot see the
  function's items: a module inside a function cannot reach them (`use super::*` gives E0425; `super::super` gives
  E0433). A macro cannot tell it is inside a function, so the error comes from rustc, not typekin.
- **Hiding `friends` and `tree`.** They have no storage to seal, and `friends` needs a user-written `of_parts` that
  constructs `Self`.
- **Rewriting paths inside string literals.** It cannot be done reliably: typekin cannot tell a path from any other
  string.
- **Rejecting non-doc `"super::…"` attribute strings.** Implemented first and removed in `c73e0ef`: such a string would
  silently resolve one module lower, but once an item takes only doc comments, lint attributes, and standard derives (a
  `#[repr]` or another macro's attribute such as `#[serde(with = "super::codec")]` is an error), no attribute it takes
  holds a path in a string.

## Consequences

- Hiding is a privacy boundary only and licenses no optimizer assumption by itself: what generated `unsafe` assumes
  rests on validation and proofs (ADR 0011), and a float's `raw()` carries no assume hints (ADR 0004). Hiding is what
  keeps those assumptions out of reach of safe code.
- The defining module cannot use `.0` or the tuple constructor (E0423); `raw()`, `make`, `try_make`, and `of` serve
  instead (ADR 0018, ADR 0024). Custom validation is a `valid` callback, never a hand-written constructor.
- Declarations inside a function body cannot see items declared in that function; those items move to module level.
  Doctests without an explicit `fn main` are wrapped by rustdoc into a function and hit the same limit.
- A user item named like the hidden module collides with it; the user renames the item.
- Typekin's own tests that read the unhidden tokens set `HideIn::Off` on the parsed configuration (unit tests); e2e
  tests use the generated API, as a downstream crate does. An unhidden integral wrapper does not own its value field
  (`Cfg::owns_value`, ADR 0011), so its generated code trusts no stored value.
- A `pub` field stays constructible. That is the caller's choice; such a wrapper does not own its value field either,
  and every operation validates its result (ADR 0011).
- Embedded `tree` output stays beside the module; nothing in the module names its nodes.
- An expansion's shape depends on what it names: the items naming a friend, and everything with a doc link, keep
  reserved bindings. Which applies is decided at expansion and is not part of the public output. Inside the nested block
  a caller's item can shadow a generated item of the outer scope of the same name; the default `__` prefix reduces that
  risk (ADR 0001).
