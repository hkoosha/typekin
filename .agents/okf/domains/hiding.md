---
type: domain
title: "Hiding and literal macros"
description: "Path anchoring, carriers, public exports and compile-time literal validation."
sources:
  - resource: "typekin macro hide, names and lit machinery; ADRs 0013, 0026 and 0034"
---
# Hiding and literal macros

## Private modules and path anchoring

- Hiding is always on for `integral` (and its overlay entry points), float, `text`, the `bitflag` root, and `packed`,
  and no key configures it (ADR 0013): the item, its generated code, and its embedded tree move into one private module
  (`__` + snake-cased name) that holds the item first, then the rest, and `$vis use` re-exports the type (bitflag: enum
  and value type) and the tree's nodes. No caller name reaches into the module by import: there is no `use super::*`,
  except `#[cfg(doc)]` for intra-doc links. Every caller path typekin writes there is anchored where it is emitted
  (`machinery::hide::Anchor`): anchored paths and primitives stay, a first segment that is a prelude name, `core`,
  `alloc`, `std`, a generic parameter of the item, or a tree node stays bare, and every other path gains `super::`. So a
  bare path into a dependency crate (`uuid::Uuid`) fails to resolve (write `::uuid::Uuid` or import it); `self::Result`
  names a local alias shadowing the prelude. A macro call where a path must be anchored (a discriminant `consts!()`) is
  an error, and so is a name declared there (`let`, an item, `match BASE { OTHER => 1, .. }`): a constant's pattern
  would silently become a binding. The caller names that do exist in the module (the item, its `const` parameters, chosen
  names such as `error = Name` and `value_name`, tree nodes) must not start with a lowercase letter
  (`machinery::names::check_case`): a generated binding of that name would become a pattern. A private field is unreachable even from the defining module. Re-anchor the item's
  visibility one level deeper (private → `pub(super)`), never widening it. `self::`/`super::` paths in the configuration
  and item gain one level, except inside visibilities (`pub(in …)`): those stay as written, and each consumer re-anchors
  them where its item lands (`inner_visibility`: hidden fields, tree nodes; tree re-exports use them as written). A
  `pub(self)` field stays private to the child. Leave string literals alone; supported attributes do not contain paths
  in strings. Types whose names snake-case alike (`HTTPServer`, `HttpServer`) cannot be hidden in one module (both
  declare `__http_server`, E0428). `HideIn::Off` is reachable only from typekin's own tests: an unhidden private field
  lets the defining module store a value outside the domain, so an integer-backed type does not own it
  (`Cfg::owns_value`) and its generated code trusts no stored value. Fn-local declarations cannot see fn-local items
  from the module; that is rustc's error, not a typekin diagnostic.

## Carrier items

- Every hidden expansion declares a carrier `{Type}Items` beside the item (ADR 0013, ADR 0026): a zero-sized `pub`
  struct with the item's generic parameters, which only typekin's code names. Every item only typekin's code calls is an
  unprefixed associated item of the carrier, never of the type (`or_panic`, `proven`, `within`, `is_valid`, proof
  constants, …), since a caller's inherent item of the name anywhere in the crate would collide with one on the type.
  The type's own expansion names the carrier directly; other expansions read what a type publishes only through its
  `Kin` trait. The one exception is a text literal macro: the type gets
  `#[doc(hidden)] pub const __TYPEKIN`, the carrier, through which its literal macro reaches the literal functions.
  Carrier bodies write the type as `Type::<Args>` where its own impls write `Self`.

## Numeric and text literals

- A validated integral, float or bitflag value type gets a literal macro by default when `try_make` is `const`.
  `with = lit_macro` can opt in even without validation, but still requires a constant check (also for text).
  An unvalidated numeric `try_make` stays `const` even under `konst = none`. `without = lit_macro` disables the macro.
  `lit_name` overrides the snake-cased name; both `lit_name` and `lit_path` require an enabled macro.
- For numbers, `name!(v)` checks `v` in a block-level `const` item named with the declaration's hash, so `cargo check`
  reports invalid values. A generic type needs `name!([Args]: v)` unless every type and const parameter has a
  default. An inline `const` block can use enclosing generic parameters, with inferred arguments (`name!(const v)`)
  or explicit ones (`name!(const [D]: v)`). Errors can then surface only at instantiation.
- Below `pub` the macro is a `macro_rules!` made path-addressable by a `use`; `pub` types export it with
  `#[macro_export]` and re-export it beside the type (rustc rejects absolute paths to macro-expanded exports).
  The expansion names the type as written,
  and a check against its published domain (`const _: () = assert!(<Type as IntKin>::DOMAIN.declaration() == HASH);`,
  `FloatKin` and `TextKin` alike, ADR 0034) rejects a different type of the same name; the export is then
  `__typekin_{name}_<hash>`, the hash of the type's name and its location (the file relative to `CARGO_MANIFEST_DIR`,
  line, column), so the same in every checkout. Two `pub` declarations at one location (a `macro_rules!` expanded twice)
  are a typekin error at the second that recommends `lit_path`. With `lit_path` (a crate-relative path) the expansion
  names `$crate::…`, a check beside the type proves the path names it (no guard), and the export is `__typekin__{name}`
  plus `__{module}` per module of the path (ADR 0034). Names, derived or `lit_name`, that are keywords or shadow prelude
  macros are rejected.
- Text defaults to a literal macro for a literal `domain` or declarative constraints without callbacks or `parsed`,
  at `stable_1_97` or later, including `nightly`. With callbacks an explicit request leaves the const-call
  check to rustc. Reject a request with `parsed` or `konst = none`.
- Check the static slice independently of building the owner (ADR 0031). The check follows `try_make` and returns `Option<__{Type}Literal>`, a proof with a private field.
  `name!("lit")` checks it in a `const _` item for `cargo check` as well as the inline `const` block that produces it;
  `name!(const v)` uses only the inline block. Construction from the proof keeps a debug assertion for validated text.
  Owned text is built at runtime; a `&'static str`-backed type can be a constant. Every mode reaches the
  carrier's `literal` and `literal_proven` through `__TYPEKIN`.

Follow the [generated name conventions](../governance/emission.md) and [constness rules](constness.md).
