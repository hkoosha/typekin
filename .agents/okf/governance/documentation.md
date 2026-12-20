---
type: governance
title: "Documentation and change discipline"
description: "Public documentation, examples, generated output and ADR evidence."
sources:
  - resource: "typekin public API documentation, example package, expansion recipe and ADR conventions"
---
# Documentation and change discipline

## Public usage

- Documentation should be practical, concise, and code-first. Do not write advertising copy.
- Explain catches and deliberate omissions, especially panic-on-invalid operations, overflow following
  `overflow-checks`, the `unsafe_code` default and what `deny` restores, `typekin` friends' trust in their source, const
  toolchain requirements, and unavailable mutable text APIs.
- Keep configuration examples explicit and compilable.
- Public generated-API changes require coordinated updates to implementation, parser and consumer tests, and source
  examples and expansions as applicable (expansions only once the user confirms further development is done). Modify
  `README.md` only when the user explicitly asks to change that README.

## Examples and expansions

- User-facing API changes: update a compact source example and its checked-in expansion when applicable (expansions only
  once the user confirms further development is done; see `typekin-example/examples/`).
- `typekin-example/examples/`: small source examples and checked-in `_exp.rs` expansions. Do not edit `_exp.rs` files directly;
  regenerate them all with `just expand` (`expandem --fix` over every example in one run, then `cargo +nightly fmt`,
  because the checked-in files are rustfmt-formatted). Regenerating expansions is slow: do not run `expandem` or
  `just expand` to update `_exp.rs` files until the user confirms that further development is done; until then, list the
  expansions a change makes stale.

## Decision records

- An ADR references only what is or will be checked into git: this repository's files and commits (`commit:path` for a
  removed file) and public URLs. Never a gitignored path such as `arena/` or `target/`, a local path such as `/tmp`, an
  agent session or transcript (even one in git history), or a commit of another local repository. A script or data an
  ADR rests on is committed with it, under `xscript/` or beside the ADR (`adr/pg_case_study/`).

See the [agent contract](agents.md) for ADR approval and pre-1.0 compatibility, [storage](../domains/storage.md) for generated documentation and the [catalog](../commands.md#commands-that-rewrite-files) for formatter effects.
