---
type: domain
title: "Hiding and literal macros"
description: "Path anchoring, carriers, public exports and compile-time literal validation."
sources:
  - resource: "typekin macro zz_hide, zz_quote and zz_lit machinery; ADRs 0001, 0013, 0026 and 0034"
---
# Hiding and literal macros

## Private modules and path anchoring

- Hiding is always on for `integral` (and its overlay entry points), float, `text`, the `bitflag` root, and `packed`,
  and no key configures it (ADR 0013): the item, its generated code, and its embedded tree move into one private module
  (`__` + snake-cased name) that holds the item first, then the rest, and `$vis use` re-exports the type (bitflag: enum
  and value type) and the tree's nodes. No caller name reaches into the module by import: there is no `use super::*`,
  except `#[cfg(doc)]` for intra-doc links. Every caller path typekin writes there is anchored where it is emitted
  (`zz_hide::Anchor`): anchored paths and primitives stay, a first segment that is a prelude name, `core`, `alloc`,
  `std`, a generic parameter of the item, or a tree node stays bare, and every other path gains `super::`. So a bare
  path into a dependency crate (`uuid::Uuid`) fails to resolve (write `::uuid::Uuid` or import it), and a macro call
  where a path must be anchored (a discriminant `consts!()`) is an error. A private field is then unreachable even from
  the defining module. The item's visibility is re-anchored one level deeper (private → `pub(super)`), never widened.
  `self::`/`super::` paths in the configuration and item gain one level, except inside visibilities (`pub(in …)`): those
  stay as written, and each consumer re-anchors them where its item lands (`inner_visibility`: hidden fields, tree
  nodes; tree re-exports use them as written). String literals are not rewritten; the attributes an item takes hold no
  paths in strings. Types whose names snake-case alike (`HTTPServer`, `HttpServer`) cannot be hidden in one module (both
  declare `__http_server`, E0428); that is a documented limitation. `HideIn::Off`, the unhidden expansion, is reachable
  only from typekin's own tests: an unhidden private field lets the defining module store a value outside the domain, so
  an integral wrapper does not own it (`Cfg::owns_value`) and its generated code trusts no stored value. Fn-local
  declarations cannot see fn-local items from the module; that is rustc's error, not a typekin diagnostic.

## Carrier items

- Every hidden expansion declares a carrier `{Type}Items` beside the item (ADR 0001, ADR 0026): a zero-sized `pub`
  struct with the item's generic parameters, which only typekin's code names. Every item only typekin's code calls is an
  unprefixed associated item of the carrier, never of the type (`or_panic`, `proven`, `within`, `is_valid`, proof
  constants, …), since a caller's inherent item of the name anywhere in the crate would collide with one on the type.
  The type's own expansion names the carrier directly; other expansions read what a type publishes only through its
  `Kin` trait. The one exception is a text type with a literal macro in the stable modes: it gets
  `#[doc(hidden)] pub const __TYPEKIN`, the carrier, through which its literal macro reaches the literal functions.
  Carrier bodies write the type as `Type::<Args>` where its own impls write `Self`.

## Numeric and text literals

- Every validated integral, float, and bitflag value type with a const `try_make` gets a literal macro named after the
  snake-cased type (`lit_name` overrides; `without = lit_macro` removes it). `name!(v)` checks `v` in a block-level
  `const` item named with the declaration's hash (reported by `cargo check`); `name!(const v)` uses an inline `const`
  block for generic contexts, and a generic type's `name!([Args]: v)` names its arguments. Below `pub` the macro is a
  `macro_rules!` made path-addressable by a `use`; `pub` types export it with `#[macro_export]` and re-export it beside
  the type (absolute paths to macro-expanded exports are rejected by rustc). The expansion names the type as written,
  and a check against its published domain (`const _: () = assert!(<Type as IntKin>::DOMAIN.declaration() == HASH);`,
  `FloatKin` and `TextKin` alike, ADR 0034) rejects a different type of the same name; the export is then
  `__typekin_{name}_<hash>`, the hash of the type's name and its location (the file relative to `CARGO_MANIFEST_DIR`,
  line, column), so the same in every checkout. Two `pub` declarations at one location (a `macro_rules!` expanded twice)
  are a typekin error at the second that recommends `lit_path`. With `lit_path` (a crate-relative path) the expansion
  names `$crate::…`, a check beside the type proves the path names it (no guard), and the export is `__typekin__{name}`
  plus `__{module}` per module of the path (ADR 0034). Names, derived or `lit_name`, that are keywords or shadow prelude
  macros are rejected.
- Text gets one too (ADR 0034), by default where its whole validation is typekin's const code (a literal `domain` or
  declarative constraints) and `konst_text_access` is on; `valid` callbacks leave it off (explicit `with = lit_macro`:
  rustc reports a non-const callback), and `parsed` or `konst = none` with it is an error. `name!("lit")` is an
  expression, not a constant: the hidden `const fn` check (`__typekin_literal`, validating
  as `try_make` does, a reason forgotten rather than dropped) returns `Option<__{Type}Literal>`, a proof with a private
  field declared beside the type; a `const _` item checks it for `cargo check`, an inline `const` block yields it, and
  `__typekin_literal_proven` builds the owner from it behind a `debug_assert!`: at runtime, or for a `&'static str` text
  as a `const fn` (by `konst_try_make`), so `name!("lit")` is then a constant (ADR 0031). The expansion reaches both
  functions through the type: in the stable modes through the handle `__TYPEKIN` and the carrier (the one handle left,
  until const trait methods stabilize), under `konst = nightly` through the const trait methods `TextKin::literal` and
  `TextKin::literal_proven` (ADR 0026).

Follow the [generated name conventions](../governance/emission.md) and [constness rules](constness.md).
