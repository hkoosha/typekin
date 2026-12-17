# ADR 0013: Hiding

- Status: Accepted (implemented; the 2026-12-17 revision of the handle is not yet implemented)
- Date: 2026-11-04 (revised 2026-12-13; 2026-12-15: caller paths anchored, no glob imports, the embedded tree in the
  module; 2026-12-17: the `__TYPEKIN` handle only for the C1 fallback)
- Related: `typekin-macros/src/zmachinery/zz_hide.rs` (`HideIn`, `ModuleName`, `HideCfg`, `Anchor`, `anchor_path`,
  `anchor_type`, `Envelope::emission`, `rewrite_child_paths`, `inner_visibility`, `Envelope`, `reparse`),
  `typekin-macros/src/lib.rs` (`expand_hideable`), `typekin-macros/src/marker_tree.rs` (`EmbeddedTree`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`check_attributes`), `typekin-macros/src/ztests/unit/t_hide.rs`,
  `typekin-macros/src/ztests/e2e/test_hide.rs`, `typekin-macros/src/ztests/e2e/fx_hide.rs`,
  `typekin-macros/src/ztests/e2e/fx_hygiene.rs`; ADR 0001, ADR 0004, ADR 0005, ADR 0011, ADR 0012, ADR 0018, ADR 0024,
  ADR 0026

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

- Hiding is always on for `integral` and its fixed-overlay entry points, `float`, `text`, `packed`, and the `bitflag`
  root, and no key configures it. The item and all generated code move into `#[doc(hidden)] mod __snake_name`, which
  holds the item first, then the generated code; `$vis use` re-exports the type at the call site (bitflag: the enum and
  the value type; packed: the record and its values struct; also the generated error types, the literal macro, and the
  text literal proof). The module is private: a re-export needs only the re-exported item to be visible enough, not the
  module, so nothing in the module gains a second public path.

- An embedded tree (`tree = …`, ADR 0015) is declared in the same module, after the item: its branches, leaves, and seal
  live in `__snake_name` and its nodes are re-exported at the call site with the tree's declared visibility. A type has
  one module, never a second one for its tree.

- By default the module is named `__` plus the snake-cased type name (a raw identifier's `r#` stripped), resolved
  through the shared names table (`ModuleName`, ADR 0001). `with = human_readable` omits the reserved prefix. Two types
  whose names snake-case alike (`HTTPServer`, `HttpServer`) cannot be hidden in one module: both expansions declare
  `__http_server`, and an expansion cannot see its sibling to report it, so rustc reports the duplicate module (E0428);
  rename one type or move it to another module.

- The item's visibility moves one level deeper (private → `pub(super)`, `pub(super)` → `pub(in super::super)`,
  `pub(in path)` re-anchored, `pub`/`pub(crate)` unchanged), so privacy checks see the same nominal visibility as
  without hiding. A field's restricted visibility is re-anchored the same way; `pub(self)` stays private to the module,
  as an unmarked field does.

- No caller name reaches into the module by import. There is no `use super::*` in an expansion that builds code (one
  exception for rustdoc, below): typekin writes every path the caller wrote that ends up inside the module anchored
  (`zz_hide::Anchor`, applied where the path is emitted, so diagnostics and messages keep the path as written):
  - a path already anchored (`::`, `crate`, `self`, `super`, `Self`, `$crate`) or a primitive (`u8`, `bool`, `char`,
    `str`) stays as written; `self::` and `super::` gain one level (`rewrite_child_paths`, below);
  - a path whose first segment is a name of the standard prelude (`Option`, `Result`, `String`, `Vec`, `Box`, …) or the
    crate `core`, `alloc`, or `std` stays bare: inside the module it resolves as at the call site, while `super::String`
    does not resolve (E0425) and neither does `super::core::…` (E0433);
  - a path whose first segment is a name the module itself declares (the item, a name exported beside it such as a
    bitflag value type or a chosen error, a generic parameter of the item, a node of the item's embedded tree) stays
    bare: it resolves to the module's own item, also where the declaration sits in a function body, whose items the
    module cannot reach through `super::`;
  - every other path gains `super::`: `super::X` reaches the caller's items, its `use` imports (renamed ones included),
    and its glob imports.

  This covers friend types, `via` types, and conversions; `valid`, `produce`, and text callbacks; `produce` and `parsed`
  types; a relative `rt_path`; packed wrapper fields; bitflag discriminants; tree leaf bindings; a text error's foreign
  payload; and the item's own bounds and `where` clauses, which are rewritten on the parsed item. Two consequences reach
  the caller (Consequences): a bare path into a dependency crate (`uuid::Uuid`) is read as the caller's item and fails
  to resolve (E0433), so it is written `::uuid::Uuid` or imported; and a caller item that shadows a prelude name
  (`type Result<T> = …`) is not found under its bare name, so it is written `self::Result`. A macro call where typekin
  must anchor a path (a discriminant `A = consts!()`) cannot be rewritten and is an error at the call asking for a
  constant or an anchored path.

- **Documentation is the one glob.** rustdoc resolves an intra-doc link in the module that declares the item, so where
  the item's, its fields', or its variants' documentation may hold a link (a `[`, or a `#[doc]` that is no literal), the
  module holds `#[cfg(doc)] #[allow(unused_imports)] use super::*;` after the item. Builds never compile it; rustdoc
  resolves names but does not type-check bodies, and an explicit item, a generic parameter, or a generated binding wins
  over a glob-imported name of the caller's.

- Paths starting with `self::` or `super::` gain one level, in both the configuration and the item: `expand_hideable`
  parses both again after `rewrite_child_paths`. `crate::` and `::` paths are not changed.

- Paths inside visibilities (`pub(in …)`) are not rewritten up front. A visibility in the configuration may apply at the
  call site (an embedded tree's re-exports) or one level deeper (its nodes, a hidden item's fields), so each consumer
  re-anchors its own (`inner_visibility`). Rewriting them up front moved a tree's re-exports one module too high.

- String literals are not rewritten: typekin cannot know which strings are paths. The attributes an item takes (doc
  comments, lint attributes, and standard derives; `check_attributes`) hold no paths in strings.

- `HideIn` keeps two values: `Default`, which every configuration gets, and `Off`, the unhidden expansion, which only
  typekin's own unit tests set on a parsed configuration to read the generated tokens. Its documentation records why no
  configuration selects it: an unhidden private field makes the undefined behavior above reachable.

- **Other expansions never reach into the module.** What another type's expansion reads of a type, it reads through the
  type path it was given. Since the 2026-12-17 revision (not yet implemented) that is the type's `IntKin`, `FloatKin`,
  or `TextKin` impl in `typekin::proof` (ADR 0026), a trait item that takes no name in the type's inherent namespace.
  The handle `__TYPEKIN`, a `#[doc(hidden)] pub const` of the carrier, remains only for the C1 fallback: a text type
  with a literal macro outside `konst = nightly`, whose per-type literal functions need const trait methods (ADR 0026).
  Until the revision every typekin type carries the handle and others read its carrier's items through it.

``` rust
#[typekin::integral(domain = 1.., valid = is_port)]
struct Port(u16);

// Expands to (abridged):
#[doc(hidden)]
mod __port {
    pub(super) struct Port(::core::num::NonZeroU16);
    const _: () = {
        // generated impls, which alone can reach `.0`:
        // `if super::is_port(value) { .. }`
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
- **Per-path `super::` prefixing as `friendship::parent_path` did it.** Rejected first: it did not reach bounds, `where`
  clauses, or attribute tokens, and a prefixed name no longer found the prelude (`super::String`). The anchoring above
  is per-path prefixing with both fixed: bounds and `where` clauses are rewritten on the parsed item, and a prelude name
  or `core`/`alloc`/`std` stays bare.
- **`use super::*` at the top of the module for every expansion.** The first design. Every generated binding then met
  every caller name, so all of them had to stay `__`-prefixed, and a caller's `const __value` (or another macro's)
  silently turned a refutable binding into a constant pattern. Scoping the import confines both to the code that names
  the caller's items.
- **Glob imports scoped to where caller names occur** (`zz_hide::Imports`: `None`, an expression-local
  `({ use super::*; check })` around a callback or discriminant; `Block`, a glob over the generated items' whole
  `const _` scope where a friend, `produce`, `rt_path`, a packed wrapper field, or `parsed` was named; `Module`, a glob
  after the item for generic items, declarations beside the item naming a caller type, and doc links). The design until
  2026-12-15, replaced by anchoring. Every scope holding a glob kept its generated names reserved: bindings, protocol
  traits, tokens, generic parameters, and helper items all had to keep `__`, and an expansion's spelling depended on
  what it named. A glob-imported caller constant turned an unprefixed refutable binding into a constant pattern
  (`Some(value)` silently matching only `value`), and the block glob reached a module-level helper of the caller's name
  first (a caller `BefriendedStorage` broke an unprefixed `BefriendedStorage` storage enum with E0599). Without any
  glob, nothing of the caller's reaches a generated name, so none needs a prefix (ADR 0001).
- **Aliases beside the item for each caller path** (`use MyFriend as __MyU32Friend0;` in the caller's module, the module
  naming `super::__MyU32Friend0`). They resolve exactly as the caller's module does, prelude names included, but they
  are generated items outside the hidden module, in the caller's namespace.
- **A separate module for the embedded tree** (`__typekin_marker_tree_for_{Type}`, private, its nodes re-exported). The
  design until 2026-12-15: two generated modules per type, beside each other in the caller's namespace.
- **An unprefixed module name (`foo` for `Foo`) as part of the contract.** It claims `foo` in the caller's module: a
  caller `mod foo` collides (E0428), and it shadows a dependency crate of that name there, so `struct Uuid` breaks the
  caller's own `uuid::…` paths beside it (a local `mod core` broke `core::primitive::u8`). `__foo` keeps the name
  deterministic and out of the way of crates.
- **A published module (`pub mod foo`, or `pub mod __foo`) holding the tree.** Every item re-exported from it (the type,
  its errors and value types, the literal macro alias, the literal proof) would gain a second public path, since a
  re-export requires the item to be at least as visible; and the re-exports need no published module.
- **Moving the item's documentation onto its re-export** so that links resolve in the caller's module. It works for the
  item's own documentation (verified with rustdoc), but its fields' and variants' documentation stays on the item and
  still resolves in the module; the `#[cfg(doc)]` glob covers all three.
- **Shadowing generated names with dummy items in each importing block.** It would neutralize collisions, but it needs a
  list of every binding name, and it hides a caller's reserved name rather than reporting it.
- **Callback bridges for fn-local declarations** (trait impls at the call site, which can name fn-local items). The
  struct's own bounds and the friend types would still have to be named inside the module, and every bridge callable
  from outside the module is also callable by the defining module. Fn-local declarations therefore cannot see the
  function's items: a module inside a function cannot reach them (`super::X` gives E0425 or E0433, as `use super::*`
  did). A macro cannot tell it is inside a function, so the error comes from rustc, not typekin.
- **Hiding `friends` and `tree`.** They have no storage to seal, and `friends` needs a user-written `of_parts` that
  constructs `Self`.
- **Rewriting paths inside string literals.** It cannot be done reliably: typekin cannot tell a path from any other
  string.
- **Rejecting non-doc `"super::…"` attribute strings.** Implemented first and removed in `c73e0ef`: such a string would
  silently resolve one module lower, but once an item takes only doc comments, lint attributes, and standard derives (a
  `#[repr]` or another macro's attribute such as `#[serde(with = "super::codec")]` is an error), no attribute it takes
  holds a path in a string.
- **Finding a type's hidden module from its path** (`__bar` beside `Bar`, a `pub` `__foo`, a `{Type}Proof` module), so
  that other expansions could read items placed there. A proc macro cannot resolve names: a renamed import, an alias, a
  re-export, or `Self` leads to the type but not to its module (ADR 0026). Other expansions go through the type's trait
  impl instead.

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
- The embedded tree's nodes live in the module and are re-exported; the type's bounds name them bare there.
- An expansion's shape no longer depends on what it names: no generated name changes spelling because a friend, a
  callback, or a generic bound is present.
- A bare path into a dependency crate is read as the caller's item: write `::uuid::Uuid`, or import the type and name it
  bare. A caller item shadowing a prelude name is named `self::Result`. rustc reports both; neither compiles to
  something else silently, except where the shadowing item and the prelude item have the same shape.
- A macro call that typekin would have to anchor a path inside (a bitflag discriminant `A = consts!()`) is an error;
  write a constant.

## Evidence

On 2026-12-15, with `rustc 1.102.0-nightly (995a63205 2026-12-14)` and rustdoc of the same toolchain, in scratch crates:
`super::X` from a child module resolved the parent's items, its renamed `use` imports, and its glob imports;
`super::String` failed with E0425 and `super::core::primitive::u8` with E0433, while both resolved bare in the child. A
child module's `#[cfg(doc)] use super::*;` let rustdoc resolve an item's link to a parent item (without it: an
unresolved link), and a parent `const value` glob-imported there beside a function matching `Some(value)` produced no
diagnostic. Through a block glob, a parent item `Storage` replaced the module's `enum Storage` inside the block (E0308),
while an item declared inside the block won over the glob-imported one; and a parent `const value` imported into a
function made `Some(value)` a constant pattern, so `Some(5)` fell through to the other arm.
