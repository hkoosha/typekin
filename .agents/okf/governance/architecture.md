---
type: governance
title: "Architecture"
description: "Workspace structure, module boundaries, shared machinery and Rust style."
sources:
  - resource: "typekin crate module layout, workspace lints, rustfmt configuration and ADR 0001"
---

## Architecture

### Implementation conventions

- Favor explicit capabilities, ownership, and constness. Reuse shared parsing and emission machinery rather than adding
  parallel syntax or generators.
- Do not create macros solely to reduce repetition.
- Reuse the shared parsers and emitters before adding macro-specific copies. Keep type-specific grammar in its type
  module.
- Parse with `syn`, emit with `quote`, and attach errors to the most relevant input span through the existing
  `MkErr`/runner machinery. Preserve the caller's syntax and spans for paths and types. For an unknown, conflicting or
  unusable setting, report the offending input rather than the generated code.
- Match local style. Explicit `return` is intentional (`needless_return = "allow"`). rustfmt uses an 80-column limit,
  vertical imports and parameters, and `ClosingNextLine` braces.
- Share genuinely common grammar and emission rules. Do not force integral ranges and text literal membership through
  the same parser.

### Module boundaries

- No new code hierarchy level shall be added unless the user approves. For a new family of generators, a new nested
  module at the root level is allowed (`src/typing/`, `src/foo/`, …); for anything else, creating any
  nested module (a directory, a module file under another module, a `mod` declared from a non-root module, or a
  `#[path]` module) requires the user's approval. The approved levels are `src/typ/` with its `bitflag/`, `float/`,
  `numeric/`, `packed/`, and `text/`, `src/typing/`, `src/domain/`, `src/machinery/` with its `facet/` and that
  one's `render/`, and `src/ztests/`, which holds the tests: `unit/` of `t_*.rs` files, and `e2e/` with its `machinery/`
  directory of helper modules (tests and fixtures stay directly in `src/ztests/e2e`). In `typekin-proof`, all of these
  are `src/v1/` with its `internal/` and `ztests/`; its `mod.rs` also re-exports the public API. Inline test modules inside
  `test_*.rs` files and inline `mod name { … }` blocks that `fx_*.rs` files use as scopes for declarations under test
  (privacy, paths, `scope = …`) are not levels of the tree.
- A `mod.rs` holds only module declarations (with their attributes) and comments. A directory's own code lives in a
  child named for what it holds (`numeric/maker.rs`, `domain/syntax.rs`, `facet/base.rs`), never in `mod.rs` and never
  in a child named after its parent. A crate root is `lib.rs` or `main.rs` (`src/ztests/e2e/main.rs`). Children drop
  their parent's prefix (`numeric/cfg.rs`); a part split off a file at the root is named after it with a suffix.
- Adding an item to a crate root `lib.rs` (`<crate>/src/lib.rs`) or to any `mod.rs` requires the user's explicit approval
  before the edit, unless the item is a `mod name;` declaration that refers to another file or directory. This covers
  functions (proc-macro entry points included), types, traits, impls, constants, statics, macros, re-exports, and inline
  `mod name { … }` blocks, whether new or moved from elsewhere. Private `use` imports that existing items need are
  exempt. Put helpers in the module that owns them instead. Approval for such an item does not relax the other rules
  here, and a new `mod name;` still follows the rule on hierarchy levels above.
- `src/machinery/` holds shared machinery, never a macro entry point. Shared machinery (its files, `src/domain/`, and
  `src/machinery/facet/` apart from the test-only `render/`) never imports a family module; a file of
  `src/machinery/` that serves one family ends with that family's name and imports only that family. A module that
  serves one family with a directory lives in that directory.

Use the [source map](../domains/sources.md) for paths relative to `typekin-macro/`. For macro work read
[emission](emission.md) and the applicable [domain contracts](../domains/index.md).
