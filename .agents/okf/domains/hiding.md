---
type: domain
title: "Hiding and literals"
description: "Path anchoring, carriers and compile-time literal validation."
sources:
  - resource: "typekin macro hide and names machinery, and the lit macro of typekin-proof; ADRs 0013, 0026 and 0034"
---
# Hiding and literals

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
  (`machinery::names::check_case`): generated code could not bind a variable of that name. A private field is unreachable even from the defining module. Re-anchor the item's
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
  `Kin` trait. The one exception is the hidden inherent function `__make_or_panic` on the type itself, since `lit!` runs
  in the caller's code (below). Carrier bodies write the type as `Type::<Args>` where its own impls write `Self`.

## Literals

- `typekin::lit!(VALUE as Type)` (`typekin-proof/src/lit.rs`, re-exported by `typekin`) is the one macro for constants
  of every type (ADR 0034). It calls the hidden inherent function `__make_or_panic` in a constant. The plain form uses a
  block-level `const` item, so `cargo check` reports an invalid value; `lit!(const VALUE as Type)` uses an inline
  `const` block, which can use enclosing generic parameters and infer arguments (`_`), and whose errors can surface only
  at instantiation. Items of a `macro_rules!` are not hygienic, so the item has a `__` name that no constant of the
  caller should have.
- `VALUE` is a literal (also a negative one), one token such as a name, or a group in parentheses: `macro_rules!` allows
  no `expr` before `as`.
- `__make_or_panic` (`machinery::lib::lit_constructor`) is `try_make` with a panic that carries the type's `Value`
  message, so `message` applies. It exists exactly where `try_make` is `const`, with or without validation and under
  `checked` too (ADR 0008): `Cfg::try_make_konst` decides for numbers, `TextMaker::ingress_konst` for a
  `&'static str` text. A bitflag value type that the user writes has none (`Cfg::user_declared`), nor has a `String`,
  `Box<str>` or `Arc<str>` text, whose value is no constant (ADR 0031). No flag or key configures it.

Follow the [generated name conventions](../governance/emission.md) and [constness rules](constness.md).
