---
type: domain
title: "Marker trees"
description: "Standalone and embedded trees, bounds, visibility and associated types."
sources:
  - resource: "typekin marker_tree generator and embedded tree declarations"
---
# Marker trees

- Standalone `tree` uses a safe, empty, non-generic, non-auto root trait without
  supertraits as a seal. Embedded `tree = NODE | [NODE | without = TRAITS, ...]` generates a private seal and re-exports
  its nodes; branches are traits, leaves are zero-sized, and omitted visibility inherits from the parent. Node names
  must be unique and branches must have children. Leaves derive the marker traits (`clone` … `ord`) and top-level
  branches require them; `without` removes exactly the named ones, and rustc reports a missing trait that another one needs. Nodes accept doc
  comments only.
- Tree associated types: branches declare `type N[: BOUNDS]`, leaves bind `type N = T;` for every name their ancestors
  declare. Undeclared names leaves bind are inferred on their parent, bounded by the deepest common node of the bound
  leaves (unbounded when a value is not a tree leaf); a name is declared once per path. `type N = A <-> B` is pure
  sugar: `type N: Branch<N = Self>` plus both leaves. Embedded trees emit their items with the re-anchored declared
  visibility (E0446 on bindings) and re-anchor binding paths unless hiding already did.

See [hiding](hiding.md) for how paths and re-exported visibility are anchored.
