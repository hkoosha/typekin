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
  `overflow-checks`, that generated code is safe unless a type has the `unsafe` overlay and what the overlay risks, that
  `TYPEKIN_UNSAFE` overrules it for the whole build, that only a vouched `friend` skips checks,
  const toolchain requirements, and unavailable mutable text APIs.
- Keep configuration examples explicit and compilable.
- Public generated-API changes require coordinated updates to implementation, parser and consumer tests, and source
  examples and expansions as applicable.
- Modify `README.md` only when the user explicitly asks to change that README. The only exemption: after moving or
  renaming files, fix the README links and references to them that the move broke, without asking. Change only the
  link or path itself, or its title. Nothing else is exempt: no rewording, reformatting, added or removed text, or
  other corrections, not even in the same line.

## Examples and expansions

- User-facing API changes: update a compact source example and its checked-in expansion when applicable
  (see `typekin-example/examples/`).
- `typekin-example/examples/`: small source examples and checked-in `_exp.rs` expansions. Do not edit `_exp.rs` files directly;
  regenerate them with `just expand`. It runs `expandem --daemon --fix` over them in one run, which also formats them,
  then puts `expand-header` of the `justfile` at the top of each. Prefer it to calling `expandem`
  yourself; where you do call it, pass `--daemon`, which keeps the analysis in a background process and makes later runs
  much faster.

## Decision records

- Record a durable choice, the problem that makes it necessary, the alternatives and the consequences. Explain why a
  concrete example distinguishes the options. State the decision in the present tense, not as an instruction, a work
  plan or an implementation report. Keep measurements only where they support the choice; distinguish what was
  measured from what the design guarantees.
- Explain the accepted choice in the decision itself. Follow the motivating case through the tradeoff: what goes wrong,
  which property matters, and how the choice preserves it. When a second question arises, show why it follows from the
  first. A list of outcomes with reasons only under rejected alternatives loses the main argument.
- Keep one decision in one record. With [approval](agents.md#decisions-reserved-for-the-user), revise that record
  and related records together. Put a displaced choice and its rationale under rejected alternatives in the original
  record, not in a later override or a chronology of revisions.
- With the same approval, move a record whose whole decision is rejected to `adr/rejected/`, with the status Rejected
  and the reason. Number rejected records downward from 0999 (the next is 0998). Rewrite the accepted records as if the
  decision had never applied: they neither cite the rejected record nor mention its mechanism.
- Keep contributor rules and verification procedures in the relevant [policy](index.md), and implementation details
  and feature inventories in the [domain contracts](../domains/index.md). Link existing owners instead of copying
  their contents.
- An ADR references only what is or will be checked into git: this repository's files and commits (`commit:path` for a
  removed file) and public URLs. Never a gitignored path such as `arena/` or `target/`, a local path such as `/tmp`, an
  agent session or transcript (even one in git history), or a commit of another local repository. A script or data an
  ADR rests on is committed with it, under `xscript/` or beside the ADR (`adr/pg_case_study/`).

See the [agent contract](agents.md) for ADR approval and pre-1.0 compatibility, [storage](../domains/storage.md) for generated documentation and the [catalog](../commands.md#commands-that-rewrite-files) for formatter effects.
